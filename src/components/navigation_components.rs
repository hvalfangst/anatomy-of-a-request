use leptos::*;
use crate::network_model::{OsiLayer, VisualizationStep};

#[component]
pub fn LayerStepNavigator(
    current_step: RwSignal<usize>,
    total_steps: usize,
    current_step_data: Memo<VisualizationStep>,
) -> impl IntoView {
    let can_prev = create_memo(move |_| current_step.get() > 0);
    let can_next = create_memo(move |_| current_step.get() < total_steps - 1);

    let go_prev = move |_| {
        if can_prev.get() {
            current_step.update(|s| *s -= 1);
        }
    };

    let go_next = move |_| {
        if can_next.get() {
            current_step.update(|s| *s += 1);
        }
    };

    let jump_to_layer = move |target_layer: OsiLayer| {
        move |_| {
            // Find the first step for the target layer
            let target_step = match target_layer {
                OsiLayer::Application => 0,
                OsiLayer::Presentation => 1,
                OsiLayer::Session => 2,
                OsiLayer::Transport => 3,
                OsiLayer::Network => 4,
                OsiLayer::DataLink => 5,
                OsiLayer::Physical => 6,
            };
            current_step.set(target_step);
        }
    };

    view! {
        <div class="navigation-container">
            <div class="step-controls">
                <button
                    class="nav-button prev"
                    disabled=move || !can_prev.get()
                    on:click=go_prev
                >
                    "← Previous"
                </button>

                <div class="step-indicator">
                    <span class="step-number">
                        "Step " {move || current_step.get() + 1} " of " {total_steps}
                    </span>
                    <span class="step-title">
                        {move || current_step_data.get().title.clone()}
                    </span>
                </div>

                <button
                    class="nav-button next"
                    disabled=move || !can_next.get()
                    on:click=go_next
                >
                    "Next →"
                </button>
            </div>

            <div class="layer-tabs">
                <For
                    each=move || OsiLayer::all()
                    key=|layer| format!("{:?}", layer)
                    children=move |layer: OsiLayer| {
                        let layer_clone = layer.clone();
                        let layer_clone2 = layer.clone();
                        let short_name = layer.short_name().to_string();
                        let is_active = create_memo(move |_| {
                            current_step_data.get().layer == layer_clone
                        });

                        view! {
                            <button
                                class=move || {
                                    let active_class = if is_active.get() { " active" } else { "" };
                                    format!("layer-tab {}{}", layer_clone2.css_class(), active_class)
                                }
                                on:click=jump_to_layer(layer.clone())
                            >
                                {short_name}
                            </button>
                        }
                    }
                />
            </div>
        </div>
    }
}
