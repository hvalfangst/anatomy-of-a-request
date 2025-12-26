# Anatomy of an HTTP Request

Interactive visualization showing the journey of transmitting "huuuuman!" through all 7 OSI network layers.

**Live Demo:** [https://yourusername.github.io/anatomy-of-a-request](https://yourusername.github.io/anatomy-of-a-request)

## Overview

This educational web application demonstrates how data travels through the OSI (Open Systems Interconnection) model layers when making an HTTP request. Watch as the simple message "huuuuman!" gets progressively wrapped in headers at each layer, from the Application layer down to the Physical layer.

## Features

- **7 OSI Layers Visualization**: Complete journey through Application, Presentation, Session, Transport, Network, Data Link, and Physical layers
- **Step-by-Step Navigation**: Manual controls to explore each layer at your own pace
- **Layered Boxes Display**: Visual representation of data encapsulation with colored, nested boxes
- **Interactive Header Inspection**: Click on any layer to see detailed header field information
- **Hex/ASCII Data View**: Toggle between hexadecimal and ASCII representations of the actual bytes
- **Timing Information**: See approximate latency for each network layer
- **Educational Tooltips**: Hover over elements for explanations of networking concepts
- **Responsive Design**: Works on desktop, tablet, and mobile devices

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install)
- [wasm-pack](https://rustwasm.github.io/wasm-pack/installer/)
- [Python](https://www.python.org/downloads/) (for local development server)

## Local Development

1. Clone the repository:
```bash
git clone https://github.com/yourusername/anatomy-of-a-request.git
cd anatomy-of-a-request
```

2. Build and serve locally:
```bash
./build_and_serve.sh
```

The application will be available at `http://localhost:8000`

## Manual Build

If you prefer to build manually:

```bash
# Clean previous builds
cargo clean

# Build WASM package
wasm-pack build --target web --out-dir pkg --no-typescript

# Serve with Python
python3 -m http.server 8000
```

## Project Structure

```
anatomy-of-a-request/
├── src/
│   ├── lib.rs                          # Application entry point
│   ├── network_model.rs                # OSI layer data structures
│   ├── components/
│   │   ├── http_request_component.rs   # Main container component
│   │   ├── navigation_components.rs    # Step controls and layer tabs
│   │   ├── visualization_components.rs # Layered box visualization
│   │   ├── inspector_components.rs     # Data and header inspectors
│   │   └── timing_components.rs        # Timing display
│   └── utils/
│       └── hex_formatter.rs            # Hex/ASCII formatting utilities
├── style.css                           # All styling and animations
├── index.html                          # HTML entry point
├── Cargo.toml                          # Rust dependencies
└── .github/workflows/deploy.yml        # GitHub Pages deployment

```

## Technology Stack

- **Rust**: Systems programming language
- **Leptos 0.6**: Reactive web framework for Rust
- **WebAssembly (WASM)**: Compile target for web deployment
- **CSS3**: Styling with gradients, transitions, and responsive design

## GitHub Pages Deployment

The project includes a GitHub Actions workflow that automatically builds and deploys to GitHub Pages on pushes to the master branch.

To set up deployment:

1. Go to your repository Settings → Pages
2. Set Source to "GitHub Actions"
3. Push to master branch to trigger deployment

## Educational Use

This visualization is designed for educational purposes to help understand:

- OSI model layer responsibilities
- Data encapsulation and protocol layering
- Network packet structure
- Header fields and their purposes
- Approximate timing of network operations

**Note**: This is a simplified model. Real network traffic involves additional complexity including:
- Packet fragmentation and reassembly
- Error handling and retransmission
- Detailed encryption processes
- Various protocol options and extensions
- Network congestion control

## Customization

To modify the message being transmitted, edit `src/lib.rs` or `src/network_model.rs` and change the message parameter:

```rust
HttpRequestBuilder::build_journey("your-custom-message!")
```

## License

MIT License - Feel free to use for educational purposes

## Acknowledgments

- Project structure inspired by the [Beyond 531](https://github.com/hvalfangst/beyond-531) training calculator
- Built with [Leptos](https://leptos.dev/)
- Compiled with [wasm-pack](https://rustwasm.github.io/wasm-pack/)

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.
