use leptos::*;
use crate::network_model::{LayerData, OsiLayer, VisualizationStep};

#[component]
pub fn LayeredBoxVisualization(
    current_step_data: Memo<VisualizationStep>,
    selected_layer: RwSignal<Option<OsiLayer>>,
) -> impl IntoView {
    view! {
        <div class="visualization-area">
            <div class="layer-stack">
                <For
                    each=move || {
                        let mut layers = current_step_data.get().layers_so_far.clone();
                        layers.reverse(); // Show from physical to application (bottom to top)
                        layers
                    }
                    key=|layer| format!("{:?}", layer.layer)
                    children=move |layer_data: LayerData| {
                        let layer = layer_data.layer.clone();
                        let layer_for_class = layer.clone();
                        let layer_for_click = layer.clone();
                        let is_selected = create_memo(move |_| {
                            selected_layer.get() == Some(layer.clone())
                        });

                        view! {
                            <div
                                class=move || {
                                    let base_class = format!("layer-box {}", layer_for_class.css_class());
                                    if is_selected.get() {
                                        format!("{} selected", base_class)
                                    } else {
                                        base_class
                                    }
                                }
                                on:click=move |_| {
                                    if selected_layer.get() == Some(layer_for_click.clone()) {
                                        selected_layer.set(None);
                                    } else {
                                        selected_layer.set(Some(layer_for_click.clone()));
                                    }
                                }
                            >
                                <div class="layer-header-label">
                                    <span class="layer-number">
                                        "L" {layer_data.layer.layer_number()}
                                    </span>
                                    <span class="layer-name">
                                        {layer_data.layer_name.clone()}
                                    </span>
                                </div>
                                <div class="layer-description">
                                    {layer_data.description.clone()}
                                </div>
                                <div class="layer-size">
                                    {layer_data.total_bytes.len()} " bytes"
                                </div>
                            </div>
                        }
                    }
                />

                <div class="core-message">
                    <div class="message-label">"Original Message"</div>
                    <div class="message-content">
                        "\"" {move || {
                            let data = current_step_data.get();
                            data.layers_so_far
                                .first()
                                .and_then(|l| String::from_utf8(l.payload.clone()).ok())
                                .unwrap_or_else(|| "huuuuman!".to_string())
                        }} "\""
                    </div>
                </div>
            </div>

            <div class="step-description">
                <h3>{move || current_step_data.get().title.clone()}</h3>
                <p>{move || current_step_data.get().description.clone()}</p>
            </div>
        </div>
    }
}
