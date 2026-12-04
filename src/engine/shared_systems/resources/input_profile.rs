// Slice 4D Shooter - the first multiplayer shooter set in 4D space
// Copyright (C) 2023-2026  Timofei Molokov

use super::*;
use crate::engine::world::input::ActionProfile;

runtime_asset!(
    InputProfileResource,
    Arc<ActionProfile>,
    "903af8b9-1917-49bb-a414-8b307b9b8291"
);

impl Asset for InputProfileResource {
    fn manager_path(key: &str) -> Result<Cow<'_, Path>, String> {
        let path = logical_path(key, "embedded");
        if path.file_name().is_none() {
            return Err(format!("Invalid input profile '{key}'"));
        }
        Ok(Cow::Owned(path.with_extension("input")))
    }
}

pub(super) struct ProfileLoader(pub Handle);

impl FyroxResourceLoader for ProfileLoader {
    fn extensions(&self) -> &[&str] {
        &["input"]
    }
    fn data_type_uuid(&self) -> Uuid {
        <InputProfileResource as TypeUuidProvider>::type_uuid()
    }
    fn load(&self, path: PathBuf, _: Arc<dyn ResourceIo>) -> BoxedLoaderFuture {
        load_on_runtime(&self.0, async move {
            let source = source::read(&path, [&path], source::Lookup::CatalogFirst).await?;
            tokio::task::spawn_blocking(move || {
                let profile = ActionProfile::parse(&source.bytes)
                    .map_err(|e| format!("{}: {e}", source.origin))?;
                Ok(LoaderPayload::new(InputProfileResource(Some(Arc::new(
                    profile,
                )))))
            })
            .await
            .map_err(|e| e.to_string())?
        })
    }
}
