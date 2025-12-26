use leptos::*;
use crate::network_model::{LayerData, OsiLayer};
use crate::utils::hex_formatter::{format_hex_view, format_ascii_view};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ViewMode {
    Hex,
    Ascii,
}

#[component]
pub fn DataInspector(
    current_data: Memo<Vec<u8>>,
) -> impl IntoView {
    let (view_mode, set_view_mode) = create_signal(ViewMode::Hex);

    view! {
        <div class="data-inspector">
            <div class="inspector-header">
                <h3>"Data View"</h3>
                <div class="view-controls">
                    <button
                        class=move || if view_mode.get() == ViewMode::Hex { "view-button active" } else { "view-button" }
                        on:click=move |_| set_view_mode.set(ViewMode::Hex)
                    >
                        "Hex"
                    </button>
                    <button
                        class=move || if view_mode.get() == ViewMode::Ascii { "view-button active" } else { "view-button" }
                        on:click=move |_| set_view_mode.set(ViewMode::Ascii)
                    >
                        "ASCII"
                    </button>
                </div>
            </div>

            <div class="data-view">
                <pre>
                    {move || {
                        let bytes = current_data.get();
                        // Limit to first 512 bytes for performance
                        let limited_bytes = if bytes.len() > 512 {
                            &bytes[..512]
                        } else {
                            &bytes[..]
                        };

                        match view_mode.get() {
                            ViewMode::Hex => format_hex_view(limited_bytes),
                            ViewMode::Ascii => format_ascii_view(limited_bytes),
                        }
                    }}
                </pre>
                {move || {
                    let bytes = current_data.get();
                    if bytes.len() > 512 {
                        view! {
                            <div class="truncation-notice">
                                "... showing first 512 of " {bytes.len()} " bytes"
                            </div>
                        }.into_view()
                    } else {
                        view! { <div></div> }.into_view()
                    }
                }}
            </div>
        </div>
    }
}

#[component]
pub fn HeaderInspector(
    selected_layer: Memo<Option<OsiLayer>>,
    layers_data: Memo<Vec<LayerData>>,
) -> impl IntoView {
    let (expanded_field, set_expanded_field) = create_signal(None::<String>);

    let selected_layer_data = create_memo(move |_| {
        if let Some(layer) = selected_layer.get() {
            layers_data.get().into_iter()
                .find(|l| l.layer == layer)
        } else {
            None
        }
    });

    view! {
        <div class="header-inspector">
            <div class="inspector-header">
                <h3>"Header Inspector"</h3>
            </div>

            {move || {
                if let Some(data) = selected_layer_data.get() {
                    view! {
                        <div class="header-content">
                            <div class="layer-info">
                                <strong>{data.layer_name.clone()}</strong>
                                <span class="layer-timing">
                                    " (" {data.timing_ms} " ms)"
                                </span>
                            </div>

                            <div class="header-fields">
                                <For
                                    each=move || selected_layer_data.get().map(|d| d.header_fields.clone()).unwrap_or_default()
                                    key=|field| field.name.clone()
                                    children=move |field| {
                                        let field_name = field.name.clone();
                                        let field_name_clone = field_name.clone();
                                        let is_expanded = create_memo(move |_| {
                                            expanded_field.get() == Some(field_name_clone.clone())
                                        });

                                        view! {
                                            <div class="header-field">
                                                <div
                                                    class="field-header"
                                                    on:click=move |_| {
                                                        if is_expanded.get() {
                                                            set_expanded_field.set(None);
                                                        } else {
                                                            set_expanded_field.set(Some(field_name.clone()));
                                                        }
                                                    }
                                                >
                                                    <span class="expand-icon">
                                                        {move || if is_expanded.get() { "▼" } else { "▶" }}
                                                    </span>
                                                    <span class="field-name">{field.name.clone()}</span>
                                                    <span class="field-value">{field.value.clone()}</span>
                                                </div>

                                                {move || {
                                                    if is_expanded.get() {
                                                        view! {
                                                            <div class="field-details">
                                                                <p class="field-description">{field.description.clone()}</p>
                                                                <div class="field-meta">
                                                                    <span>"Offset: " {field.bit_offset} " bits"</span>
                                                                    <span>" | Length: " {field.bit_length} " bits"</span>
                                                                </div>
                                                                <div class="field-tooltip">
                                                                    {field.tooltip.clone()}
                                                                </div>
                                                            </div>
                                                        }.into_view()
                                                    } else {
                                                        view! { <div></div> }.into_view()
                                                    }
                                                }}
                                            </div>
                                        }
                                    }
                                />
                            </div>
                        </div>
                    }.into_view()
                } else {
                    view! {
                        <div class="no-layer-selected">
                            <p>"Click on a layer in the visualization to inspect its headers"</p>
                        </div>
                    }.into_view()
                }
            }}
        </div>
    }
}
