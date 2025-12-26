use leptos::*;
use crate::network_model::{HttpRequestBuilder, OsiLayer};
use crate::components::{
    LayerStepNavigator,
    LayeredBoxVisualization,
    DataInspector,
    HeaderInspector,
    TimingDisplay,
};

#[component]
pub fn HttpRequestVisualizer() -> impl IntoView {
    let current_step = create_rw_signal(0_usize);
    let selected_layer = create_rw_signal(None::<OsiLayer>);

    let journey = create_memo(move |_| {
        HttpRequestBuilder::build_journey("huuuuman!")
    });

    let total_steps = create_memo(move |_| journey.get().steps.len());

    let current_step_data = create_memo(move |_| {
        let j = journey.get();
        let step = current_step.get();
        j.steps.get(step).cloned().unwrap_or_else(|| j.steps[0].clone())
    });

    let current_data = create_memo(move |_| {
        current_step_data.get().current_data.clone()
    });

    let layers_data = create_memo(move |_| {
        current_step_data.get().layers_so_far.clone()
    });

    // Reset selected layer when step changes
    create_effect(move |_| {
        current_step.get();
        selected_layer.set(None);
    });

    view! {
        <div class="visualizer-container">
            <div class="visualizer-header">
                <h1>"Anatomy of an HTTP Request"</h1>
                <p class="subtitle">
                    "Visualizing the journey of \"huuuuman!\" through the OSI network layers"
                </p>
            </div>

            <LayerStepNavigator
                current_step=current_step
                total_steps=total_steps.get()
                current_step_data=current_step_data
            />

            <div class="main-content">
                <div class="visualization-panel">
                    <LayeredBoxVisualization
                        current_step_data=current_step_data
                        selected_layer=selected_layer
                    />
                </div>

                <div class="inspector-panel">
                    <DataInspector
                        current_data=current_data
                    />

                    <HeaderInspector
                        selected_layer=create_memo(move |_| selected_layer.get())
                        layers_data=layers_data
                    />

                    <TimingDisplay
                        journey=journey
                        current_step=create_memo(move |_| current_step.get())
                    />
                </div>
            </div>

            <div class="footer-info">
                <p>
                    "This is a simplified educational visualization. Real network traffic involves "
                    "additional complexity including fragmentation, retransmission, encryption details, "
                    "and more."
                </p>
            </div>
        </div>
    }
}
