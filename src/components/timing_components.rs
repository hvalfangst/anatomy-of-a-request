use leptos::*;
use crate::network_model::HttpRequestJourney;

#[component]
pub fn TimingDisplay(
    journey: Memo<HttpRequestJourney>,
    current_step: Memo<usize>,
) -> impl IntoView {
    view! {
        <div class="timing-display">
            <div class="timing-header">
                <h3>"Network Timing"</h3>
                <div class="total-time">
                    "Total: " {move || format!("{:.2}", journey.get().total_timing_ms)} " ms"
                </div>
            </div>

            <div class="timing-breakdown">
                <For
                    each=move || journey.get().steps.clone()
                    key=|step| step.step_number
                    children=move |step| {
                        let step_number = step.step_number;
                        let layer = step.layer.clone();
                        let layer_clone = layer.clone();
                        let layer_full_name = layer.full_name().to_string();
                        let layer_css_class = layer_clone.css_class().to_string();
                        let is_current = create_memo(move |_| {
                            current_step.get() == step_number
                        });

                        let layer_data = step.layers_so_far.last().cloned();
                        let timing_value = layer_data.as_ref().map(|l| format!("{:.2} ms", l.timing_ms)).unwrap_or_default();

                        view! {
                            <div
                                class=move || {
                                    let base = "timing-item";
                                    if is_current.get() {
                                        format!("{} current", base)
                                    } else if current_step.get() > step_number {
                                        format!("{} completed", base)
                                    } else {
                                        base.to_string()
                                    }
                                }
                            >
                                <div class="timing-item-header">
                                    <span class="timing-layer-name">
                                        {layer_full_name}
                                    </span>
                                    <span class="timing-value">
                                        {timing_value}
                                    </span>
                                </div>
                                <div class="timing-bar-container">
                                    <div
                                        class=format!("timing-bar {}", layer_css_class)
                                        style=move || {
                                            let width_percent = if let Some(data) = &layer_data {
                                                (data.timing_ms / journey.get().total_timing_ms * 100.0).min(100.0)
                                            } else {
                                                0.0
                                            };
                                            format!("width: {}%", width_percent)
                                        }
                                    ></div>
                                </div>
                            </div>
                        }
                    }
                />
            </div>

            <div class="timing-legend">
                <p class="timing-note">
                    "Approximate timing showing typical latency for each layer in a local network request"
                </p>
            </div>
        </div>
    }
}
