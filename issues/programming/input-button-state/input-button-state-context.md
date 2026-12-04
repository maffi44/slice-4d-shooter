# Context: Preserve short presses and multiple input bindings

[Current task](input-button-state.md). This file preserves discussion and historical proposals; the current task states the latest scope and decisions. Dates below describe discussions, not completion.

Review point 4. On 2026-11-16 the author requested an issue but explicitly said he had not checked the behavior. Do not label this user-verified.

Removing `Arc<Mutex>` was an accepted simplification because input is collected on one thread; see [refactoring context](../engine-refactoring-world-isolation/), §8 and §24.9. That ownership decision remains useful and does not require restoring locks to fix event semantics.

2026-12-04. [accepted] Регрессия WorldInput воспроизводит два полных нажатия между шагами, автоповтор, перекрывающиеся удержания клавиатуры, двух геймпадов и владельца. Проверены единственное отпускание последнего источника и независимые состояния мира. [Реализация и проверки](../world-systems-and-input/world-step-input/)

## 2026-12-04 — Закрытие ревью

[accepted] Автор принял исправление коротких нажатий и независимых удержаний в составе WorldInput. Отключение устройства с несовпадающим ID отслеживается в [отдельной задаче](../window-device-disconnect/).
