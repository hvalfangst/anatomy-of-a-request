use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum OsiLayer {
    Application,
    Presentation,
    Session,
    Transport,
    Network,
    DataLink,
    Physical,
}

impl OsiLayer {
    pub fn all() -> Vec<OsiLayer> {
        vec![
            OsiLayer::Application,
            OsiLayer::Presentation,
            OsiLayer::Session,
            OsiLayer::Transport,
            OsiLayer::Network,
            OsiLayer::DataLink,
            OsiLayer::Physical,
        ]
    }

    pub fn short_name(&self) -> &str {
        match self {
            OsiLayer::Application => "L7: App",
            OsiLayer::Presentation => "L6: Pres",
            OsiLayer::Session => "L5: Sess",
            OsiLayer::Transport => "L4: Trans",
            OsiLayer::Network => "L3: Net",
            OsiLayer::DataLink => "L2: Link",
            OsiLayer::Physical => "L1: Phys",
        }
    }

    pub fn full_name(&self) -> &str {
        match self {
            OsiLayer::Application => "Application Layer",
            OsiLayer::Presentation => "Presentation Layer",
            OsiLayer::Session => "Session Layer",
            OsiLayer::Transport => "Transport Layer",
            OsiLayer::Network => "Network Layer",
            OsiLayer::DataLink => "Data Link Layer",
            OsiLayer::Physical => "Physical Layer",
        }
    }

    pub fn layer_number(&self) -> usize {
        match self {
            OsiLayer::Application => 7,
            OsiLayer::Presentation => 6,
            OsiLayer::Session => 5,
            OsiLayer::Transport => 4,
            OsiLayer::Network => 3,
            OsiLayer::DataLink => 2,
            OsiLayer::Physical => 1,
        }
    }

    pub fn css_class(&self) -> &str {
        match self {
            OsiLayer::Application => "layer-application",
            OsiLayer::Presentation => "layer-presentation",
            OsiLayer::Session => "layer-session",
            OsiLayer::Transport => "layer-transport",
            OsiLayer::Network => "layer-network",
            OsiLayer::DataLink => "layer-datalink",
            OsiLayer::Physical => "layer-physical",
        }
    }
}

impl fmt::Display for OsiLayer {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.full_name())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct HeaderField {
    pub name: String,
    pub value: String,
    pub description: String,
    pub bit_offset: usize,
    pub bit_length: usize,
    pub tooltip: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayerData {
    pub layer: OsiLayer,
    pub layer_name: String,
    pub header_fields: Vec<HeaderField>,
    pub payload: Vec<u8>,
    pub total_bytes: Vec<u8>,
    pub description: String,
    pub timing_ms: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VisualizationStep {
    pub step_number: usize,
    pub layer: OsiLayer,
    pub title: String,
    pub description: String,
    pub current_data: Vec<u8>,
    pub layers_so_far: Vec<LayerData>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HttpRequestJourney {
    pub original_message: String,
    pub steps: Vec<VisualizationStep>,
    pub total_timing_ms: f64,
}

pub struct HttpRequestBuilder;

impl HttpRequestBuilder {
    pub fn build_journey(message: &str) -> HttpRequestJourney {
        let mut steps = Vec::new();
        let mut current_data;
        let mut step_number = 0;

        // Layer 7: Application (HTTP)
        let http_layer = Self::create_http_layer(message);
        current_data = http_layer.total_bytes.clone();
        steps.push(VisualizationStep {
            step_number,
            layer: OsiLayer::Application,
            title: "HTTP Request Formation".to_string(),
            description: "Application constructs HTTP POST request with message in body".to_string(),
            current_data: current_data.clone(),
            layers_so_far: vec![http_layer.clone()],
        });
        step_number += 1;

        // Layer 6: Presentation (Character Encoding)
        let presentation_layer = Self::create_presentation_layer(&current_data);
        current_data = presentation_layer.total_bytes.clone();
        steps.push(VisualizationStep {
            step_number,
            layer: OsiLayer::Presentation,
            title: "Character Encoding".to_string(),
            description: "Data is encoded in UTF-8 format for transmission".to_string(),
            current_data: current_data.clone(),
            layers_so_far: vec![http_layer.clone(), presentation_layer.clone()],
        });
        step_number += 1;

        // Layer 5: Session (TLS Session)
        let session_layer = Self::create_session_layer(&current_data);
        current_data = session_layer.total_bytes.clone();
        steps.push(VisualizationStep {
            step_number,
            layer: OsiLayer::Session,
            title: "TLS Session Establishment".to_string(),
            description: "Secure session is established for encrypted communication".to_string(),
            current_data: current_data.clone(),
            layers_so_far: vec![http_layer.clone(), presentation_layer.clone(), session_layer.clone()],
        });
        step_number += 1;

        // Layer 4: Transport (TCP)
        let tcp_layer = Self::create_tcp_layer(&current_data);
        current_data = tcp_layer.total_bytes.clone();
        steps.push(VisualizationStep {
            step_number,
            layer: OsiLayer::Transport,
            title: "TCP Segmentation".to_string(),
            description: "Data is segmented and TCP header added for reliable delivery".to_string(),
            current_data: current_data.clone(),
            layers_so_far: vec![
                http_layer.clone(),
                presentation_layer.clone(),
                session_layer.clone(),
                tcp_layer.clone(),
            ],
        });
        step_number += 1;

        // Layer 3: Network (IP)
        let ip_layer = Self::create_ip_layer(&current_data);
        current_data = ip_layer.total_bytes.clone();
        steps.push(VisualizationStep {
            step_number,
            layer: OsiLayer::Network,
            title: "IP Packet Formation".to_string(),
            description: "IP header added with source and destination addresses".to_string(),
            current_data: current_data.clone(),
            layers_so_far: vec![
                http_layer.clone(),
                presentation_layer.clone(),
                session_layer.clone(),
                tcp_layer.clone(),
                ip_layer.clone(),
            ],
        });
        step_number += 1;

        // Layer 2: Data Link (Ethernet)
        let ethernet_layer = Self::create_ethernet_layer(&current_data);
        current_data = ethernet_layer.total_bytes.clone();
        steps.push(VisualizationStep {
            step_number,
            layer: OsiLayer::DataLink,
            title: "Ethernet Frame Creation".to_string(),
            description: "Ethernet header and trailer added for local network delivery".to_string(),
            current_data: current_data.clone(),
            layers_so_far: vec![
                http_layer.clone(),
                presentation_layer.clone(),
                session_layer.clone(),
                tcp_layer.clone(),
                ip_layer.clone(),
                ethernet_layer.clone(),
            ],
        });
        step_number += 1;

        // Layer 1: Physical (Binary)
        let physical_layer = Self::create_physical_layer(&current_data);
        current_data = physical_layer.total_bytes.clone();
        steps.push(VisualizationStep {
            step_number,
            layer: OsiLayer::Physical,
            title: "Physical Transmission".to_string(),
            description: "Data converted to electrical signals for transmission over cable".to_string(),
            current_data: current_data.clone(),
            layers_so_far: vec![
                http_layer.clone(),
                presentation_layer.clone(),
                session_layer.clone(),
                tcp_layer.clone(),
                ip_layer.clone(),
                ethernet_layer.clone(),
                physical_layer.clone(),
            ],
        });

        let total_timing = steps.iter().map(|s| {
            s.layers_so_far.last().map(|l| l.timing_ms).unwrap_or(0.0)
        }).sum();

        HttpRequestJourney {
            original_message: message.to_string(),
            steps,
            total_timing_ms: total_timing,
        }
    }

    fn create_http_layer(message: &str) -> LayerData {
        let http_request = format!(
            "POST /api/message HTTP/1.1\r\n\
             Host: example.com\r\n\
             Content-Type: text/plain\r\n\
             Content-Length: {}\r\n\
             \r\n\
             {}",
            message.len(),
            message
        );

        let header_fields = vec![
            HeaderField {
                name: "Method".to_string(),
                value: "POST".to_string(),
                description: "HTTP method indicating we're sending data to the server".to_string(),
                bit_offset: 0,
                bit_length: 32,
                tooltip: "POST is used to submit data to be processed".to_string(),
            },
            HeaderField {
                name: "Path".to_string(),
                value: "/api/message".to_string(),
                description: "The endpoint on the server that will receive our message".to_string(),
                bit_offset: 40,
                bit_length: 96,
                tooltip: "URL path specifies which resource to access".to_string(),
            },
            HeaderField {
                name: "Host".to_string(),
                value: "example.com".to_string(),
                description: "Domain name of the target server".to_string(),
                bit_offset: 200,
                bit_length: 88,
                tooltip: "Host header is required in HTTP/1.1".to_string(),
            },
            HeaderField {
                name: "Content-Type".to_string(),
                value: "text/plain".to_string(),
                description: "Indicates the media type of the message body".to_string(),
                bit_offset: 320,
                bit_length: 80,
                tooltip: "Tells the server how to interpret the body data".to_string(),
            },
            HeaderField {
                name: "Content-Length".to_string(),
                value: message.len().to_string(),
                description: "Number of bytes in the message body".to_string(),
                bit_offset: 440,
                bit_length: 64,
                tooltip: "Helps the server know how much data to read".to_string(),
            },
        ];

        let total_bytes = http_request.as_bytes().to_vec();
        let payload = message.as_bytes().to_vec();

        LayerData {
            layer: OsiLayer::Application,
            layer_name: "HTTP".to_string(),
            header_fields,
            payload,
            total_bytes,
            description: "HTTP request with headers and message body".to_string(),
            timing_ms: 0.5,
        }
    }

    fn create_presentation_layer(data: &[u8]) -> LayerData {
        let header_fields = vec![
            HeaderField {
                name: "Encoding".to_string(),
                value: "UTF-8".to_string(),
                description: "Character encoding standard for the data".to_string(),
                bit_offset: 0,
                bit_length: 8,
                tooltip: "UTF-8 can represent any Unicode character".to_string(),
            },
            HeaderField {
                name: "Compression".to_string(),
                value: "None".to_string(),
                description: "No compression applied to this small message".to_string(),
                bit_offset: 8,
                bit_length: 8,
                tooltip: "Compression would reduce data size for larger messages".to_string(),
            },
        ];

        LayerData {
            layer: OsiLayer::Presentation,
            layer_name: "Presentation".to_string(),
            header_fields,
            payload: data.to_vec(),
            total_bytes: data.to_vec(),
            description: "Data representation and encoding".to_string(),
            timing_ms: 0.1,
        }
    }

    fn create_session_layer(data: &[u8]) -> LayerData {
        let header_fields = vec![
            HeaderField {
                name: "Session ID".to_string(),
                value: "0x7F3A29B1".to_string(),
                description: "Unique identifier for this TLS session".to_string(),
                bit_offset: 0,
                bit_length: 32,
                tooltip: "Session ID allows resuming previous secure sessions".to_string(),
            },
            HeaderField {
                name: "Cipher Suite".to_string(),
                value: "TLS_AES_256_GCM_SHA384".to_string(),
                description: "Encryption algorithms used for this session".to_string(),
                bit_offset: 32,
                bit_length: 16,
                tooltip: "Modern cipher suite providing strong encryption".to_string(),
            },
        ];

        LayerData {
            layer: OsiLayer::Session,
            layer_name: "TLS Session".to_string(),
            header_fields,
            payload: data.to_vec(),
            total_bytes: data.to_vec(),
            description: "Secure session management".to_string(),
            timing_ms: 25.0,
        }
    }

    fn create_tcp_layer(data: &[u8]) -> LayerData {
        let header_fields = vec![
            HeaderField {
                name: "Source Port".to_string(),
                value: "54321".to_string(),
                description: "Port number on the sender's machine".to_string(),
                bit_offset: 0,
                bit_length: 16,
                tooltip: "Randomly assigned ephemeral port for this connection".to_string(),
            },
            HeaderField {
                name: "Destination Port".to_string(),
                value: "443".to_string(),
                description: "Port number on the receiver (HTTPS)".to_string(),
                bit_offset: 16,
                bit_length: 16,
                tooltip: "Port 443 is the standard port for HTTPS traffic".to_string(),
            },
            HeaderField {
                name: "Sequence Number".to_string(),
                value: "1000".to_string(),
                description: "Position of this segment in the data stream".to_string(),
                bit_offset: 32,
                bit_length: 32,
                tooltip: "Ensures data arrives in the correct order".to_string(),
            },
            HeaderField {
                name: "Acknowledgment".to_string(),
                value: "5000".to_string(),
                description: "Next sequence number expected from receiver".to_string(),
                bit_offset: 64,
                bit_length: 32,
                tooltip: "Confirms successful receipt of previous data".to_string(),
            },
            HeaderField {
                name: "Flags".to_string(),
                value: "PSH, ACK".to_string(),
                description: "Control flags for connection management".to_string(),
                bit_offset: 96,
                bit_length: 16,
                tooltip: "PSH=Push data immediately, ACK=Acknowledge previous data".to_string(),
            },
            HeaderField {
                name: "Window Size".to_string(),
                value: "65535".to_string(),
                description: "Amount of data sender can receive".to_string(),
                bit_offset: 112,
                bit_length: 16,
                tooltip: "Used for flow control to prevent overwhelming receiver".to_string(),
            },
            HeaderField {
                name: "Checksum".to_string(),
                value: "0x3F2A".to_string(),
                description: "Error detection code".to_string(),
                bit_offset: 128,
                bit_length: 16,
                tooltip: "Verifies data wasn't corrupted during transmission".to_string(),
            },
        ];

        let tcp_header = vec![
            0xD4, 0x31, // Source port (54321)
            0x01, 0xBB, // Dest port (443)
            0x00, 0x00, 0x03, 0xE8, // Seq number (1000)
            0x00, 0x00, 0x13, 0x88, // Ack number (5000)
            0x50, 0x18, // Data offset + flags
            0xFF, 0xFF, // Window size
            0x3F, 0x2A, // Checksum
            0x00, 0x00, // Urgent pointer
        ];

        let mut total_bytes = tcp_header.clone();
        total_bytes.extend_from_slice(data);

        LayerData {
            layer: OsiLayer::Transport,
            layer_name: "TCP".to_string(),
            header_fields,
            payload: data.to_vec(),
            total_bytes,
            description: "Reliable, ordered delivery with error checking".to_string(),
            timing_ms: 50.0,
        }
    }

    fn create_ip_layer(data: &[u8]) -> LayerData {
        let header_fields = vec![
            HeaderField {
                name: "Version".to_string(),
                value: "4".to_string(),
                description: "IP version (IPv4)".to_string(),
                bit_offset: 0,
                bit_length: 4,
                tooltip: "IPv4 is still the most widely used IP version".to_string(),
            },
            HeaderField {
                name: "Header Length".to_string(),
                value: "20 bytes".to_string(),
                description: "Size of the IP header".to_string(),
                bit_offset: 4,
                bit_length: 4,
                tooltip: "Minimum IPv4 header size is 20 bytes".to_string(),
            },
            HeaderField {
                name: "Total Length".to_string(),
                value: (20 + data.len()).to_string(),
                description: "Total size of IP packet (header + data)".to_string(),
                bit_offset: 16,
                bit_length: 16,
                tooltip: "Maximum size is 65,535 bytes".to_string(),
            },
            HeaderField {
                name: "Protocol".to_string(),
                value: "6 (TCP)".to_string(),
                description: "Indicates TCP is the next layer protocol".to_string(),
                bit_offset: 72,
                bit_length: 8,
                tooltip: "Protocol number 6 identifies TCP traffic".to_string(),
            },
            HeaderField {
                name: "Source IP".to_string(),
                value: "192.168.1.100".to_string(),
                description: "IP address of the sender".to_string(),
                bit_offset: 96,
                bit_length: 32,
                tooltip: "Private IP address on local network".to_string(),
            },
            HeaderField {
                name: "Destination IP".to_string(),
                value: "93.184.216.34".to_string(),
                description: "IP address of example.com".to_string(),
                bit_offset: 128,
                bit_length: 32,
                tooltip: "Public IP address of the destination server".to_string(),
            },
        ];

        let ip_header = vec![
            0x45, // Version + IHL
            0x00, // DSCP + ECN
            0x00, (20 + data.len()) as u8, // Total length
            0x1A, 0x2B, // Identification
            0x40, 0x00, // Flags + Fragment offset
            0x40, // TTL
            0x06, // Protocol (TCP)
            0xB8, 0x61, // Header checksum
            192, 168, 1, 100, // Source IP
            93, 184, 216, 34, // Dest IP
        ];

        let mut total_bytes = ip_header.clone();
        total_bytes.extend_from_slice(data);

        LayerData {
            layer: OsiLayer::Network,
            layer_name: "IPv4".to_string(),
            header_fields,
            payload: data.to_vec(),
            total_bytes,
            description: "Routing and addressing across networks".to_string(),
            timing_ms: 10.0,
        }
    }

    fn create_ethernet_layer(data: &[u8]) -> LayerData {
        let header_fields = vec![
            HeaderField {
                name: "Destination MAC".to_string(),
                value: "00:1A:2B:3C:4D:5E".to_string(),
                description: "MAC address of the next hop (router)".to_string(),
                bit_offset: 0,
                bit_length: 48,
                tooltip: "Physical address of the network interface".to_string(),
            },
            HeaderField {
                name: "Source MAC".to_string(),
                value: "AA:BB:CC:DD:EE:FF".to_string(),
                description: "MAC address of this computer's network card".to_string(),
                bit_offset: 48,
                bit_length: 48,
                tooltip: "Unique identifier of the sender's network interface".to_string(),
            },
            HeaderField {
                name: "EtherType".to_string(),
                value: "0x0800 (IPv4)".to_string(),
                description: "Protocol type of the payload".to_string(),
                bit_offset: 96,
                bit_length: 16,
                tooltip: "0x0800 indicates IPv4 packet follows".to_string(),
            },
            HeaderField {
                name: "Frame Check".to_string(),
                value: "0x7F3C5A9B".to_string(),
                description: "CRC32 checksum for error detection".to_string(),
                bit_offset: (14 + data.len()) * 8,
                bit_length: 32,
                tooltip: "Detects transmission errors on the physical link".to_string(),
            },
        ];

        let ethernet_header = vec![
            0x00, 0x1A, 0x2B, 0x3C, 0x4D, 0x5E, // Dest MAC
            0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF, // Source MAC
            0x08, 0x00, // EtherType
        ];

        let mut total_bytes = ethernet_header.clone();
        total_bytes.extend_from_slice(data);
        total_bytes.extend_from_slice(&[0x7F, 0x3C, 0x5A, 0x9B]); // FCS trailer

        LayerData {
            layer: OsiLayer::DataLink,
            layer_name: "Ethernet".to_string(),
            header_fields,
            payload: data.to_vec(),
            total_bytes,
            description: "Frame formatting for local network delivery".to_string(),
            timing_ms: 1.0,
        }
    }

    fn create_physical_layer(data: &[u8]) -> LayerData {
        let header_fields = vec![
            HeaderField {
                name: "Preamble".to_string(),
                value: "10101010... (7 bytes)".to_string(),
                description: "Synchronization pattern for receiver".to_string(),
                bit_offset: 0,
                bit_length: 56,
                tooltip: "Helps receiver synchronize with incoming signal".to_string(),
            },
            HeaderField {
                name: "Start Frame".to_string(),
                value: "10101011".to_string(),
                description: "Delimiter indicating start of frame".to_string(),
                bit_offset: 56,
                bit_length: 8,
                tooltip: "Signals that actual data is about to begin".to_string(),
            },
            HeaderField {
                name: "Encoding".to_string(),
                value: "Manchester".to_string(),
                description: "Signal encoding scheme".to_string(),
                bit_offset: 64,
                bit_length: 0,
                tooltip: "Manchester encoding embeds clock signal in data".to_string(),
            },
        ];

        let mut preamble = vec![0xAA; 7]; // 7 bytes of 10101010
        preamble.push(0xAB); // Start frame delimiter

        let mut total_bytes = preamble.clone();
        total_bytes.extend_from_slice(data);

        LayerData {
            layer: OsiLayer::Physical,
            layer_name: "Physical".to_string(),
            header_fields,
            payload: data.to_vec(),
            total_bytes,
            description: "Electrical signals transmitted over cable".to_string(),
            timing_ms: 0.05,
        }
    }
}
