// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use super::{passes::begin_pass, GpuContext};
mod pipeline;
use fyrox_core::{
    algebra::{Point2, Vector2},
    parking_lot::Mutex,
};
use fyrox_ui::{
    brush::Brush,
    draw::{CommandTexture, RenderData},
    texture::TextureResource,
    UserInterface,
};
pub(crate) use pipeline::HudPipeline;
use std::{collections::HashMap, ops::Range, task::Poll};

/// The producer and reader exchange complete packets. Neither locks the other during
/// layout, texture upload or GPU encoding. A paused slot retains only the newest update.
#[derive(Default)]
pub(crate) struct HudMailbox(Mutex<Exchange>);

#[derive(Default)]
struct Exchange {
    packet: HudPacket,
    pending: bool,
}

#[derive(Default)]
pub(crate) struct HudPacket {
    geometry: RenderData,
    size: Vector2<f32>,
    fills: Vec<Option<(TextureResource, [f32; 4])>>,
}

impl HudMailbox {
    pub fn publish(&self, ui: &mut UserInterface, packet: &mut HudPacket) {
        packet.size = ui.screen_size();
        std::mem::swap(&mut packet.geometry, &mut ui.drawing_context.render_data);
        packet.fills.clear();
        packet
            .fills
            .extend(packet.geometry.command_buffer.iter().map(|cmd| {
                let state = cmd.material.state();
                let material = state.data_ref()?;
                let mask = material.texture("fillMask")?;
                let fyrox_material::MaterialProperty::Vector4(value) = material
                    .property_group_ref("properties")?
                    .property_ref("maskFill")?
                else {
                    return None;
                };
                Some((mask, (*value).into()))
            }));
        let mut exchange = self.0.lock();
        std::mem::swap(&mut exchange.packet, packet);
        exchange.pending = true;
        drop(exchange);
        // Return the retired buffers to Fyrox for its next collection.
        std::mem::swap(&mut packet.geometry, &mut ui.drawing_context.render_data);
        ui.drawing_context.render_data.clear();
        packet.fills.clear();
    }

    fn receive(&self, packet: &mut HudPacket) -> bool {
        let mut exchange = self.0.lock();
        if exchange.pending {
            std::mem::swap(&mut exchange.packet, packet);
            exchange.pending = false;
            true
        } else {
            false
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    position: [f32; 2],
    uv: [f32; 2],
    color: [f32; 4],
    fill: [f32; 4],
    gradient_vector: [f32; 2],
    gradient: [u32; 3], // stop offset, count and radial flag
}

enum ImageSource {
    Static(wgpu::BindGroup),
    Target(TextureResource),
}

struct WidgetDraw {
    vertices: Range<u32>,
    clip: [f32; 4],
    clip_vertices: Option<Range<u32>>,
    extent: Option<[u32; 2]>,
    source: ImageSource,
    mask: wgpu::BindGroup,
}

/// GPU and staging storage is retained by the render slot for the world's lifetime.
#[derive(Default)]
pub(crate) struct WorldHudRenderer {
    packet: HudPacket,
    buffer: Option<wgpu::Buffer>,
    vertices: Vec<Vertex>,
    draws: Vec<WidgetDraw>,
    waiting_for_texture: bool,
    stops: Vec<[f32; 8]>,
    gradients: Option<(wgpu::Buffer, wgpu::BindGroup)>,
    stencil: Option<wgpu::TextureView>,
    // A resizing child retains the sampled generation until its parent arranges the new aspect.
    targets: HashMap<(u64, Option<[u32; 2]>), Option<(wgpu::TextureView, wgpu::BindGroup)>>,
}

impl WorldHudRenderer {
    fn prepare(&mut self, gpu: &GpuContext, pipeline: &mut HudPipeline) {
        self.waiting_for_texture = false;
        self.vertices.clear();
        self.draws.clear();
        let geometry = std::mem::take(&mut self.packet.geometry);
        let size = self.packet.size;
        self.stops.clear();
        for (command, material) in geometry.command_buffer.iter().zip(&self.packet.fills) {
            let mut fill = [0., 0., 0., -1.];
            let mut mask = pipeline.white.clone();
            if let Some((texture, parameters)) = material {
                fill = *parameters;
                match pipeline.image(gpu, texture) {
                    Poll::Ready(Some(ImageSource::Static(group))) => mask = group,
                    Poll::Pending => {
                        self.waiting_for_texture = true;
                        continue;
                    }
                    _ => continue,
                }
            }
            let source = match &command.texture {
                CommandTexture::None => ImageSource::Static(pipeline.white.clone()),
                CommandTexture::Texture(texture) => match pipeline.image(gpu, texture) {
                    Poll::Ready(Some(source)) => source,
                    Poll::Ready(None) => continue,
                    Poll::Pending => {
                        self.waiting_for_texture = true;
                        continue;
                    }
                },
                CommandTexture::Font {
                    font,
                    height,
                    page_index,
                } => match pipeline.font(gpu, font, *height, *page_index) {
                    Poll::Ready(Some(source)) => source,
                    Poll::Ready(None) => continue,
                    Poll::Pending => {
                        self.waiting_for_texture = true;
                        continue;
                    }
                },
            };
            let (color, origin, direction, radial, stops) = match &command.brush {
                Brush::Solid(color) => (*color, Vector2::zeros(), Vector2::zeros(), false, &[][..]),
                Brush::LinearGradient { from, to, stops } => (
                    fyrox_core::color::Color::WHITE,
                    *from,
                    to - from,
                    false,
                    stops.as_slice(),
                ),
                Brush::RadialGradient { center, stops } => (
                    fyrox_core::color::Color::WHITE,
                    *center,
                    Vector2::zeros(),
                    true,
                    stops.as_slice(),
                ),
            };
            let tint = color.srgb_to_linear_f32();
            let gradient = [
                self.stops.len() as u32,
                stops.len() as u32,
                u32::from(radial),
            ];
            for point in stops {
                let c = point.color.srgb_to_linear_f32();
                self.stops
                    .push([c.x, c.y, c.z, c.w, point.stop, 0., 0., 0.]);
            }
            let ndc = |p: Vector2<f32>| [2. * p.x / size.x - 1., 1. - 2. * p.y / size.y];
            let clip_vertices = command.clipping_geometry.as_ref().map(|shape| {
                let start = self.vertices.len() as u32;
                for tri in &shape.triangle_buffer {
                    for index in tri.0 {
                        let pos = command.transform.transform_point(&Point2::from(
                            shape.vertex_buffer[index as usize].pos,
                        ));
                        self.vertices.push(Vertex {
                            position: ndc(pos.coords),
                            ..bytemuck::Zeroable::zeroed()
                        });
                    }
                }
                start..self.vertices.len() as u32
            });
            let start = self.vertices.len() as u32;
            for triangle in &geometry.triangle_buffer[command.triangles.clone()] {
                for index in triangle.0 {
                    let v = &geometry.vertex_buffer[index as usize];
                    let pos = command.transform.transform_point(&Point2::from(v.pos));
                    let mut color = v.color.srgb_to_linear_f32().component_mul(&tint);
                    color.w *= command.opacity;
                    let mut gradient_vector = [0.; 2];
                    if !stops.is_empty() {
                        let local = (v.pos - command.bounds.position)
                            .component_div(&command.bounds.size.map(|s| s.max(f32::EPSILON)))
                            - origin;
                        gradient_vector = if radial {
                            local.into()
                        } else {
                            [
                                local.dot(&direction) / direction.norm_squared().max(f32::EPSILON),
                                0.,
                            ]
                        };
                    }
                    self.vertices.push(Vertex {
                        gradient,
                        gradient_vector,
                        position: ndc(pos.coords),
                        uv: v.tex_coord.into(),
                        color: color.into(),
                        fill,
                    });
                }
            }
            let bounds = command.clip_bounds;
            let extent = command.measured_texture_size.map(Into::into);
            if let ImageSource::Target(image) = &source {
                let key = image.key();
                self.targets.entry((key, extent)).or_default();
            }
            self.draws.push(WidgetDraw {
                extent,
                vertices: start..self.vertices.len() as u32,
                source,
                mask,
                clip_vertices,
                clip: [
                    bounds.x() / size.x,
                    bounds.y() / size.y,
                    (bounds.x() + bounds.w()) / size.x,
                    (bounds.y() + bounds.h()) / size.y,
                ],
            });
        }
        self.targets.retain(|&(key, extent), _| {
            self.draws.iter().any(|d| {
                d.extent == extent
                    && matches!(&d.source,ImageSource::Target(image) if image.key()==key)
            })
        });
        self.packet.geometry = geometry;
        if !self.waiting_for_texture {
            self.packet.geometry.clear();
            self.packet.fills.clear();
        }
        let bytes = bytemuck::cast_slice(&self.vertices);
        if bytes.is_empty() {
            return;
        }
        if self.stops.is_empty() {
            self.stops.push([0.; 8]);
        }
        let stop_bytes = bytemuck::cast_slice(self.stops.as_slice());
        if self
            .gradients
            .as_ref()
            .is_none_or(|(b, _)| b.size() < stop_bytes.len() as u64)
        {
            let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Fyrox brush stops"),
                size: stop_bytes.len().next_power_of_two() as u64,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::STORAGE,
                mapped_at_creation: false,
            });
            let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Fyrox brushes"),
                layout: &pipeline.gradient_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                }],
            });
            self.gradients = Some((buffer, group));
        }
        gpu.queue
            .write_buffer(&self.gradients.as_ref().unwrap().0, 0, stop_bytes);
        if self
            .buffer
            .as_ref()
            .is_none_or(|buffer| buffer.size() < bytes.len() as u64)
        {
            self.buffer = Some(gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Fyrox HUD vertices"),
                size: bytes.len().next_power_of_two() as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        gpu.queue
            .write_buffer(self.buffer.as_ref().unwrap(), 0, bytes);
    }

    pub fn encode<'a>(
        &mut self,
        gpu: &GpuContext,
        pipeline: &mut HudPipeline,
        mailbox: &HudMailbox,
        encoder: &mut wgpu::CommandEncoder,
        output: &wgpu::TextureView,
        mut target: impl FnMut(u64) -> Option<(&'a wgpu::TextureView, bool)>,
    ) {
        if mailbox.receive(&mut self.packet) || self.waiting_for_texture {
            self.prepare(gpu, pipeline);
        }
        if self.draws.is_empty() {
            return;
        }

        let w = output.texture().width() as f32;
        let h = output.texture().height() as f32;
        let mut remaining = self.draws.as_mut_slice();
        while !remaining.is_empty() {
            let clipped = remaining[0].clip_vertices.is_some();
            let count = if clipped {
                1
            } else {
                remaining
                    .iter()
                    .take_while(|d| d.clip_vertices.is_none())
                    .count()
            };
            let (batch, rest) = remaining.split_at_mut(count);
            remaining = rest;
            let mut pass = if clipped {
                let size = output.texture().size();
                if self
                    .stencil
                    .as_ref()
                    .is_none_or(|s| s.texture().size() != size)
                {
                    self.stencil = Some(
                        gpu.device
                            .create_texture(&wgpu::TextureDescriptor {
                                label: Some("Fyrox clip mask"),
                                size,
                                mip_level_count: 1,
                                sample_count: 1,
                                dimension: wgpu::TextureDimension::D2,
                                format: wgpu::TextureFormat::Stencil8,
                                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                                view_formats: &[],
                            })
                            .create_view(&Default::default()),
                    );
                }
                encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("Clipped Fyrox widget"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: output,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Load,
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: self.stencil.as_ref().unwrap(),
                        depth_ops: None,
                        stencil_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(0),
                            store: wgpu::StoreOp::Discard,
                        }),
                    }),
                    ..Default::default()
                })
            } else {
                begin_pass(encoder, output, wgpu::LoadOp::Load, "Fyrox world HUD")
            };
            pass.set_vertex_buffer(0, self.buffer.as_ref().unwrap().slice(..));
            pass.set_bind_group(2, &self.gradients.as_ref().unwrap().1, &[]);
            for draw in batch {
                let [x, y, right, bottom] = draw.clip.map(|v| v.clamp(0.0, 1.0));
                let (x, y, right, bottom) = (
                    (x * w).floor() as u32,
                    (y * h).floor() as u32,
                    (right * w).ceil() as u32,
                    (bottom * h).ceil() as u32,
                );
                if right <= x || bottom <= y {
                    continue;
                }
                pass.set_scissor_rect(x, y, right - x, bottom - y);
                let group = match &mut draw.source {
                    ImageSource::Static(group) => &*group,
                    ImageSource::Target(image) => {
                        let key = image.key();
                        let cached = self.targets.get_mut(&(key, draw.extent)).unwrap();
                        let Some((view, opaque)) = target(key) else {
                            *cached = None;
                            continue;
                        };
                        if draw.extent.is_none_or(|extent| {
                            extent == [view.texture().width(), view.texture().height()]
                        }) && cached.as_ref().is_none_or(|(old, _)| old != view)
                        {
                            *cached = Some((view.clone(), pipeline.binding(gpu, view, opaque)));
                        }
                        let Some((_, group)) = cached.as_ref() else {
                            continue;
                        };
                        group
                    }
                };
                pass.set_bind_group(0, group, &[]);
                pass.set_bind_group(1, &draw.mask, &[]);
                if let Some(clip) = &draw.clip_vertices {
                    pass.set_stencil_reference(1);
                    pass.set_pipeline(&pipeline.mask_pipeline);
                    pass.draw(clip.clone(), 0..1);
                    pass.set_pipeline(&pipeline.clipped_pipeline);
                } else {
                    pass.set_pipeline(&pipeline.pipeline);
                }
                pass.draw(draw.vertices.clone(), 0..1);
            }
        }
    }
}

#[cfg(test)]
pub(super) mod tests;
