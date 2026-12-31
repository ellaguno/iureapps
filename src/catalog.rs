//! Catálogo de apps de Iurefficient y la regla para escoger el instalador de cada equipo.
//!
//! Las apps Tauri publican sus instaladores como
//! `<Producto>_<versión>_<orden>-<plataforma>[-variante].<ext>`, p. ej.
//! `IureTranscribe_0.8.2_3-linux-x64-vulkan.AppImage`, junto con su `.sig` (minisign).

use crate::github::{Asset, Release};
use crate::system::{Arch, Os, PkgFamily, SystemInfo, Vendor};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Packaging {
    /// Instaladores de Tauri con el esquema de nombres de arriba.
    Tauri,
    /// IureVoz: cargo-deb, cargo-generate-rpm, Inno Setup y WiX con el esquema de nombres de
    /// Tauri (`IureVoz-<ver>-linux-x64.deb`, `-linux-x64.rpm`, `-windows-x64.exe`,
    /// `-macos-universal.app.tar.gz`) y `SHA256SUMS`. El `.exe` es de Inno Setup: se instala con `/VERYSILENT`, no con `/S`.
    Inno,
    /// Apps en Rust de la suite (`cargo xtask dist` / `package`), con `SHA256SUMS`:
    /// `<bin>-<ver>-x86_64-linux.tar.gz` y, con cargo-packager, `<bin>_<ver>_x86_64.AppImage`,
    /// `<bin>_<ver>_amd64.deb`, `<bin>_<ver>_x64-setup.exe` y `<Producto>_<ver>_<aarch64|x64>.dmg`.
    Packager,
}

pub struct AppDef {
    pub id: &'static str,
    pub name: &'static str,
    /// Repositorio de GitHub de donde salen las releases (el de descargas si el código es privado).
    pub repo: &'static str,
    pub description: &'static str,
    /// Qué es, en pocas palabras (mosaico).
    pub tagline: &'static str,
    /// Segunda línea discreta del mosaico.
    pub hint: &'static str,
    /// Color de acento (RGB) para el mosaico.
    pub accent: [u8; 3],
    /// En exploración o desarrollo temprano (sección aparte del mosaico).
    pub experimental: bool,
    pub packaging: Packaging,
    pub oses: &'static [Os],
    /// Tiene variantes de aceleración (CPU / CUDA / Vulkan / Metal).
    pub gpu_variants: bool,
    /// Nombres posibles del ejecutable instalado por .deb/.rpm en /usr/bin.
    pub linux_bins: &'static [&'static str],
    /// Clave pública minisign del actualizador de Tauri (base64, como en tauri.conf.json).
    pub pubkey: Option<&'static str>,
    pub note: &'static str,
    /// Su ficha en Microsoft Store: en Windows se instala desde ahí (y la Store la actualiza).
    pub store: Option<MsStore>,
}

/// Una app publicada en Microsoft Store (Partner Center › Identidad del producto).
pub struct MsStore {
    /// Store ID (`9N…`), para abrir la ficha.
    pub product_id: &'static str,
    /// `Package/Identity/Name` del MSIX, para encontrarla instalada.
    pub identity: &'static str,
    /// Cómo se numera el paquete, para mostrar la versión de GitHub que le corresponde.
    pub version: StoreVersion,
}

/// Esquemas de versión de los MSIX de la suite (la Store no acepta un primer número 0 y exige
/// el cuarto en 0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoreVersion {
    /// Primer número más 1: `0.8.2` → `1.8.2.0`.
    PlusOne,
    /// El de `cargo xtask` (IureDesk, IureProject): además, la etapa va en el tercer número,
    /// `parche × 1000 + etapa` (alfa 0+n, beta 300+n, rc 600+n, final 999):
    /// `0.1.0-beta.12` → `1.1.312.0`, `0.2.0` → `1.2.999.0`.
    Suite,
}

impl MsStore {
    /// Ficha en la app de Microsoft Store.
    pub fn url(&self) -> String {
        format!("ms-windows-store://pdp/?productid={}", self.product_id)
    }

    /// Ficha en el navegador (para enlazarla o si no hay app de la Store).
    pub fn web_url(&self) -> String {
        format!("https://apps.microsoft.com/detail/{}", self.product_id)
    }
}

pub(crate) const KEY_8F1B: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDhGMUI0OEUxNjg1NjE1MjUKUldRbEZWWm80VWdiajlpRzB5WFRKY0RFZ01VVGN0TVMrV01LQjZWTUNTa3JsV0VoMFRWQTlmbmUK";
const KEY_E017: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEUwMTc4NjI1QkY2NjQyQ0IKUldUTFFtYS9KWVlYNEw1ZDQ0VEJNK2pQMGQ2UEJTSWJnZEhyOXZnVUYzWFRURUM5S1RJVmdpbGEK";
/// Clave de IureDesk (`docs/minisign.pub` de su repo, en base64). No es Tauri: firma con
/// `cargo xtask sign`, en el mismo formato.
const KEY_3B1C: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDNCMUM1M0Q1OUUxMjk0OTEKUldTUmxCS2UxVk1jTzQydXdwNGpjS0NrNnV6SkpiOEYveTg2Nm9QV05GVlE5TTlrR0RFeVdFc1AK";
const ALL: &[Os] = &[Os::Linux, Os::Windows, Os::MacOs];

pub static APPS: &[AppDef] = &[
    AppDef {
        id: "iureditor",
        name: "iureditor",
        repo: "ellaguno/iureditor",
        description:
            "Markdown como texto enriquecido, con Mermaid y LaTeX; exporta a PDF, Word o HTML.",
        tagline: "Editor de Markdown",
        hint: "Exporta a PDF, Word y HTML",
        accent: [59, 130, 246],
        experimental: false,
        packaging: Packaging::Tauri,
        oses: ALL,
        gpu_variants: false,
        linux_bins: &["iureditor"],
        pubkey: Some(KEY_8F1B),
        note: "",
        store: Some(MsStore {
            product_id: "9PGZLZSHS5XK",
            identity: "LaloAbueliux.IureEditor",
            version: StoreVersion::PlusOne,
        }),
    },
    AppDef {
        id: "iuretranscribe",
        name: "iureTranscribe",
        repo: "ellaguno/iuretranscribe",
        description:
            "Transcribe reuniones y grabaciones en tu equipo con Whisper; resumen y minuta.",
        tagline: "Transcripción y minutas",
        hint: "Whisper local: CPU, CUDA, Vulkan o Metal",
        accent: [20, 184, 166],
        experimental: false,
        packaging: Packaging::Tauri,
        oses: ALL,
        gpu_variants: true,
        linux_bins: &["iuretranscribe", "IureTranscribe", "iure-transcribe"],
        pubkey: Some(KEY_8F1B),
        note: "",
        store: Some(MsStore {
            product_id: "9PBCZ8SZ1M4N",
            identity: "LaloAbueliux.IureTranscribe",
            version: StoreVersion::PlusOne,
        }),
    },
    AppDef {
        id: "iureocr",
        name: "iureOCR",
        repo: "ellaguno/iureocr",
        description:
            "Convierte escaneos y fotos de documentos en PDF con texto buscable (Tesseract).",
        tagline: "OCR de documentos",
        hint: "PDF con texto buscable, con Tesseract",
        accent: [239, 68, 68],
        experimental: false,
        packaging: Packaging::Tauri,
        oses: ALL,
        gpu_variants: false,
        linux_bins: &["iureocr", "IureOCR", "iure-ocr"],
        pubkey: Some(KEY_E017),
        note: "",
        store: Some(MsStore {
            product_id: "9NZL739QJHSF",
            identity: "LaloAbueliux.IureOCR",
            version: StoreVersion::PlusOne,
        }),
    },
    AppDef {
        id: "iuredav",
        name: "iureDav",
        repo: "ellaguno/iuredav",
        description: "Tu servidor WebDAV (o Iurefficient) como una carpeta más del equipo.",
        tagline: "Unidad WebDAV",
        hint: "Iurefficient como una carpeta del equipo",
        accent: [245, 158, 11],
        experimental: false,
        packaging: Packaging::Tauri,
        oses: ALL,
        gpu_variants: false,
        linux_bins: &["iuredav-app", "IureDav", "iuredav", "iure-dav"],
        pubkey: Some(KEY_8F1B),
        note: "En Windows instala para todo el equipo: pedirá permiso de administrador.",
        store: None,
    },
    AppDef {
        id: "iurevoz",
        name: "iureVoz",
        repo: "ellaguno/iurevoz",
        description: "Dictado y control del escritorio por voz, local y sólo CPU.",
        tagline: "Dictado por voz",
        hint: "Local y sin GPU; GNOME en Wayland, Windows y macOS",
        accent: [139, 92, 246],
        experimental: false,
        packaging: Packaging::Inno,
        // macOS desde la 0.4.0 (app universal; las versiones anteriores no la publicaron).
        oses: ALL,
        gpu_variants: false,
        linux_bins: &["iurevoz"],
        pubkey: None,
        note: "Versión alfa. En Linux, pensado para GNOME en Wayland; en Windows se instala para el usuario; en macOS pide permiso de micrófono y de Accesibilidad (para escribir lo dictado).",
        store: Some(MsStore {
            product_id: "9NK5ZQB4V74V",
            identity: "LaloAbueliux.IureVoz",
            version: StoreVersion::PlusOne,
        }),
    },
    AppDef {
        id: "iuredesk",
        name: "iureDesk",
        // Código abierto: los releases están en el propio repo (ya no en iuredesk-releases).
        repo: "ellaguno/iuredesk",
        description: "Correo, calendario, contactos, notas y tareas; integrado con Iurefficient.",
        tagline: "Correo y agenda",
        hint: "Reemplaza Outlook, Thunderbird y Apple Mail",
        // Azul del logotipo de Iurefficient (`iurefficient-ui`, `tokens::brand::BLUE`).
        accent: [6, 80, 236],
        experimental: false,
        // Rust puro (cargo-packager), pero publica con el esquema de nombres de Tauri y firma
        // minisign (`cargo xtask package` y `cargo xtask sign` de IureDesk).
        packaging: Packaging::Tauri,
        oses: ALL,
        gpu_variants: false,
        linux_bins: &["iuredesk"],
        pubkey: Some(KEY_3B1C),
        note: "Versión alfa. Windows: instalador .exe (por usuario) o .msi (para todo el equipo).",
        store: Some(MsStore {
            product_id: "9NH18RPKM251",
            identity: "LaloAbueliux.IureDesk",
            version: StoreVersion::Suite,
        }),
    },
    AppDef {
        id: "iureproject",
        name: "iureProject",
        repo: "ellaguno/iureproject-releases",
        description: "Gestión de proyectos en Rust puro, compatible con Microsoft Project.",
        tagline: "Gestión de proyectos",
        hint: "Compatible con archivos de MS Project",
        accent: [34, 197, 94],
        experimental: false,
        packaging: Packaging::Packager,
        // Windows: el .msi desde la 0.2.0-alpha.15. macOS: .dmg universal, firmado y notarizado.
        oses: ALL,
        gpu_variants: false,
        linux_bins: &["iureproject"],
        pubkey: None,
        note:
            "Versión alfa. Linux x64 (.deb, .rpm o .tar.gz), Windows (.msi) y macOS (.dmg universal).",
        store: Some(MsStore {
            product_id: "9PD8BXKJMGHQ",
            identity: "LaloAbueliux.IureProject",
            version: StoreVersion::Suite,
        }),
    },
    AppDef {
        id: "iurefiles",
        name: "iureFiles",
        repo: "ellaguno/iurefiles",
        description:
            "Encuentra tus archivos por nombre, tipo, fecha o contenido, y velos sin abrir otra app: documentos, páginas web, comprimidos, planes, 3D y música. Ordénalos por cliente y proyecto, halla los repetidos y mira en un mapa qué ocupa tu espacio.",
        tagline: "Buscador de archivos",
        hint: "Por nombre y contenido; índice local y cifrado",
        accent: [236, 72, 153],
        experimental: false,
        // Rust puro, como IureDesk, y con su esquema de nombres
        // (`IureFiles_<ver>_3-linux-x64.AppImage`). Por ahora sólo publica para Linux x64.
        packaging: Packaging::Tauri,
        oses: ALL,
        gpu_variants: false,
        linux_bins: &["iurefiles"],
        // Sin clave de firma por ahora: se comprueba contra el `SHA256SUMS` de su release.
        pubkey: None,
        note: "Versión temprana, por ahora sólo para Linux x64. Necesita un llavero (GNOME Keyring o KWallet) para cifrar su índice.",
        store: None,
    },
];

/// Apps de Iurefficient para teléfono y tableta (mosaico de la cuenta). `None`: todavía no
/// está publicada y se muestra como «Próximamente».
/// iPhone y iPad, por ahora en beta pública con TestFlight (aún no en la App Store).
pub const MOBILE_IOS: Option<&str> = Some("https://testflight.apple.com/join/ZrE87s45");
pub const MOBILE_ANDROID: Option<&str> = None;

/// Una forma de instalar una de las [`EXTRAS`].
pub struct Way {
    pub label: &'static str,
    /// Sistema donde es la forma recomendada (acción principal del mosaico).
    pub os: Option<Os>,
    pub action: WayAction,
}

pub enum WayAction {
    /// Asset de la última release cuyo nombre termina así (si aún no se consultó, la página
    /// de la release).
    Asset(&'static str),
    /// Comando que se copia al portapapeles.
    Command(&'static str),
    Url(&'static str),
}

/// De dónde sale un elemento de la carpeta «Más apps».
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// App que se instala aparte, con sus releases.
    App,
    /// Proyecto propio en que se basan las apps (biblioteca, sin instalador ni releases).
    Base,
    /// Fork de otro proyecto (`dueño/repo` del original), para mejorarlo o para aparecer en él.
    Fork(&'static str),
}

/// Otras apps de uso de Iurefficient que el lanzador no instala, y los proyectos en que se
/// basan: van en la carpeta del mosaico, con su ficha y cómo obtenerlos.
pub struct ExtraDef {
    pub id: &'static str,
    /// Icono: el de la app; un proyecto sin icono propio usa el de Iurefficient
    /// (`"iurefficient"`) y un fork el genérico (`"fork"`).
    pub icon: &'static str,
    pub origin: Origin,
    pub name: &'static str,
    pub repo: &'static str,
    pub description: &'static str,
    pub tagline: &'static str,
    pub hint: &'static str,
    pub accent: [u8; 3],
    /// Dónde corre, para la etiqueta del mosaico.
    pub platforms: &'static str,
    /// Qué es (etiqueta de estado del mosaico).
    pub kind: &'static str,
    pub ways: &'static [Way],
}

pub static EXTRAS: &[ExtraDef] = &[
    ExtraDef {
        id: "iureapps",
        icon: "iureapps",
        origin: Origin::App,
        name: "iureApps",
        repo: "ellaguno/iureapps",
        description: "Este lanzador: instala, actualiza y abre las apps de escritorio de Iurefficient.",
        tagline: "Lanzador de la suite",
        hint: "Todas las apps de la suite en un lugar",
        accent: [6, 80, 236],
        platforms: "Linux · Windows · macOS",
        kind: "Esta app",
        ways: &[
            Way {
                label: "Descargar .deb (Debian, Ubuntu)",
                os: Some(Os::Linux),
                action: WayAction::Asset("_amd64.deb"),
            },
            Way {
                label: "Descargar .rpm (Fedora, openSUSE)",
                os: None,
                action: WayAction::Asset(".x86_64.rpm"),
            },
            Way {
                label: "Descargar binario Linux (.tar.gz)",
                os: None,
                action: WayAction::Asset("-linux-x64.tar.gz"),
            },
            Way {
                label: "Descargar instalador de Windows",
                os: Some(Os::Windows),
                action: WayAction::Asset("-windows-x64.exe"),
            },
            Way {
                label: "Descargar .dmg de macOS",
                os: Some(Os::MacOs),
                action: WayAction::Asset("-macos-universal.dmg"),
            },
            Way {
                label: "Copiar la liga de descarga",
                os: None,
                action: WayAction::Command("https://github.com/ellaguno/iureapps/releases/latest"),
            },
        ],
    },
    ExtraDef {
        id: "iureti",
        icon: "iureti",
        origin: Origin::App,
        name: "iureTI",
        repo: "ellaguno/iureTI",
        description: "Sonda que descubre PCs, servidores, switches, impresoras y access points de la red y los manda al inventario de Iurefficient.",
        tagline: "Sensor de inventario",
        hint: "Descubre los equipos de la red",
        accent: [14, 165, 233],
        platforms: "Linux · Raspberry Pi · Docker",
        kind: "Servicio para Linux",
        ways: &[
            Way {
                label: "Copiar comando de instalación (Linux)",
                os: Some(Os::Linux),
                action: WayAction::Command(
                    "curl -fsSL https://github.com/ellaguno/iureTI/releases/latest/download/install.sh | sudo sh",
                ),
            },
            Way {
                label: "Copiar comando de Docker",
                os: None,
                action: WayAction::Command(
                    "docker run -d --name iureti --network host --restart unless-stopped -v iureti-data:/data ghcr.io/ellaguno/iureti:latest",
                ),
            },
            Way {
                label: "Descargar .deb amd64",
                os: None,
                action: WayAction::Asset("_amd64.deb"),
            },
            Way {
                label: "Descargar .deb arm64 (Raspberry Pi)",
                os: None,
                action: WayAction::Asset("_arm64.deb"),
            },
            Way {
                label: "Instrucciones de instalación",
                os: None,
                action: WayAction::Url(
                    "https://github.com/ellaguno/iureTI/blob/main/README.es.md#instalar-una-sonda-servicio",
                ),
            },
        ],
    },
    ExtraDef {
        id: "iurefficient-ui",
        icon: "iurefficient",
        origin: Origin::Base,
        name: "iurefficient-ui",
        repo: "ellaguno/iurefficient-ui",
        description: "Kit de interfaz compartido por las apps de escritorio de Iurefficient, en Rust y egui: tema claro y oscuro, tipografía, iconos, ventana y textos en español e inglés. Lo usan iureDesk, iureditor e iureProject.",
        tagline: "Kit de interfaz de la suite",
        hint: "Base de las apps de escritorio",
        accent: [99, 102, 241],
        platforms: "Biblioteca de Rust",
        kind: "Proyecto base",
        ways: BASE_WAYS_UI,
    },
    ExtraDef {
        id: "iure-doc",
        icon: "iurefficient",
        origin: Origin::Base,
        name: "iure-doc",
        repo: "ellaguno/iure-doc",
        description: "El documento de la suite: Markdown que se lee y se vuelve a escribir sin pérdidas, su editor por bloques para egui (WYSIWYG, tablas, diagramas, corrector) y la exportación a HTML, DOCX y PDF. Lo usan iureDesk, iureditor e iureProject.",
        tagline: "Documento y editor Markdown",
        hint: "Base de las apps de escritorio",
        accent: [16, 185, 129],
        platforms: "Biblioteca de Rust",
        kind: "Proyecto base",
        ways: BASE_WAYS_DOC,
    },
    ExtraDef {
        id: "iurefficient-connect",
        icon: "iurefficient",
        origin: Origin::Base,
        name: "iurefficient-connect",
        repo: "ellaguno/iurefficient-connect",
        description: "Conector común de las apps de escritorio con una instancia de Iurefficient: inicio de sesión, REST, WebDAV, MCP y la sesión guardada en el llavero del sistema. Lo usan este lanzador y todas las apps de la suite.",
        tagline: "Conector con Iurefficient",
        hint: "Base de las apps de escritorio",
        accent: [245, 158, 11],
        platforms: "Biblioteca de Rust",
        kind: "Proyecto base",
        ways: BASE_WAYS_CONNECT,
    },
    ExtraDef {
        id: "mermaid",
        icon: "fork",
        origin: Origin::Fork("xmiksay/mermaid"),
        name: "mermaid",
        repo: "ellaguno/mermaid",
        description: "Fork del motor de diagramas Mermaid en Rust (mermaid-svg) con el que iureDesk e iureditor dibujan diagramas, mapas mentales y Gantt. Las correcciones se proponen al proyecto original.",
        tagline: "Diagramas Mermaid en Rust",
        hint: "Fork de xmiksay/mermaid",
        accent: [100, 116, 139],
        platforms: "Biblioteca de Rust",
        kind: "Fork",
        ways: FORK_WAYS_MERMAID,
    },
    ExtraDef {
        id: "awesome-mcp-servers",
        icon: "fork",
        origin: Origin::Fork("punkpeye/awesome-mcp-servers"),
        name: "awesome-mcp-servers",
        repo: "ellaguno/awesome-mcp-servers",
        description: "Fork de la lista de servidores MCP más conocida, para proponer en ella los servidores MCP de las apps de la suite (como los de iureTranscribe e iureOCR).",
        tagline: "Lista de servidores MCP",
        hint: "Fork de punkpeye/awesome-mcp-servers",
        accent: [100, 116, 139],
        platforms: "Lista en GitHub",
        kind: "Fork",
        ways: FORK_WAYS_MCP,
    },
    ExtraDef {
        id: "awesome-markdown-editors",
        icon: "fork",
        origin: Origin::Fork("mundimark/awesome-markdown-editors"),
        name: "awesome-markdown-editors",
        repo: "ellaguno/awesome-markdown-editors",
        description: "Fork de la lista de editores de Markdown, para proponer en ella a iureditor.",
        tagline: "Lista de editores Markdown",
        hint: "Fork de mundimark/awesome-markdown-editors",
        accent: [100, 116, 139],
        platforms: "Lista en GitHub",
        kind: "Fork",
        ways: FORK_WAYS_MD,
    },
    ExtraDef {
        id: "winget-pkgs",
        icon: "fork",
        origin: Origin::Fork("microsoft/winget-pkgs"),
        name: "winget-pkgs",
        repo: "ellaguno/winget-pkgs",
        description: "Fork del repositorio de paquetes de winget (el administrador de paquetes de Windows), desde donde se proponen los manifiestos de las apps de la suite para instalarlas con «winget install».",
        tagline: "Paquetes de winget",
        hint: "Fork de microsoft/winget-pkgs",
        accent: [100, 116, 139],
        platforms: "Repositorio de manifiestos",
        kind: "Fork",
        ways: FORK_WAYS_WINGET,
    },
];

/// Formas de obtener un proyecto que no se instala: verlo en GitHub y copiar cómo clonarlo; en
/// un fork, también el original.
macro_rules! repo_ways {
    ($name:ident, $repo:literal) => {
        const $name: &[Way] = &[
            Way {
                label: "Ver en GitHub",
                os: None,
                action: WayAction::Url(concat!("https://github.com/", $repo)),
            },
            Way {
                label: "Copiar el comando para clonarlo",
                os: None,
                action: WayAction::Command(concat!("git clone https://github.com/", $repo)),
            },
        ];
    };
    ($name:ident, $repo:literal, $upstream:literal) => {
        const $name: &[Way] = &[
            Way {
                label: "Ver el fork en GitHub",
                os: None,
                action: WayAction::Url(concat!("https://github.com/", $repo)),
            },
            Way {
                label: "Ver el proyecto original",
                os: None,
                action: WayAction::Url(concat!("https://github.com/", $upstream)),
            },
            Way {
                label: "Copiar el comando para clonarlo",
                os: None,
                action: WayAction::Command(concat!("git clone https://github.com/", $repo)),
            },
        ];
    };
}
repo_ways!(BASE_WAYS_UI, "ellaguno/iurefficient-ui");
repo_ways!(BASE_WAYS_DOC, "ellaguno/iure-doc");
repo_ways!(BASE_WAYS_CONNECT, "ellaguno/iurefficient-connect");
repo_ways!(FORK_WAYS_MERMAID, "ellaguno/mermaid", "xmiksay/mermaid");
repo_ways!(
    FORK_WAYS_MCP,
    "ellaguno/awesome-mcp-servers",
    "punkpeye/awesome-mcp-servers"
);
repo_ways!(
    FORK_WAYS_MD,
    "ellaguno/awesome-markdown-editors",
    "mundimark/awesome-markdown-editors"
);
repo_ways!(
    FORK_WAYS_WINGET,
    "ellaguno/winget-pkgs",
    "microsoft/winget-pkgs"
);

pub fn find(id: &str) -> Option<&'static AppDef> {
    APPS.iter().find(|a| a.id.eq_ignore_ascii_case(id))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Variant {
    Cpu,
    Cuda,
    Vulkan,
    /// Apple Silicon (whisper.cpp con Metal).
    Metal,
}

impl Variant {
    pub fn label(self) -> &'static str {
        match self {
            Variant::Cpu => "CPU",
            Variant::Cuda => "NVIDIA CUDA",
            Variant::Vulkan => "GPU Vulkan",
            Variant::Metal => "Apple Metal",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "cpu" => Some(Variant::Cpu),
            "cuda" | "nvidia" => Some(Variant::Cuda),
            "vulkan" => Some(Variant::Vulkan),
            "metal" => Some(Variant::Metal),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Format {
    AppImage,
    Deb,
    Rpm,
    /// Instalador NSIS de Windows (`.exe`, admite `/S`).
    WinExe,
    /// Windows Installer (`.msi`), con `msiexec`.
    Msi,
    /// `.app.tar.gz` de macOS.
    MacApp,
    /// Binarios sueltos en `.tar.gz` (Linux), sin instalador.
    TarGz,
    /// Paquete MSIX instalado desde Microsoft Store (lo actualiza la Store).
    MsStore,
}

impl Format {
    pub fn label(self) -> &'static str {
        match self {
            Format::AppImage => "AppImage",
            Format::Deb => ".deb",
            Format::Rpm => ".rpm",
            Format::WinExe => "Instalador .exe",
            Format::Msi => "Instalador .msi",
            Format::MacApp => ".app",
            Format::TarGz => "Binario .tar.gz",
            Format::MsStore => "Microsoft Store",
        }
    }
    fn ext(self) -> &'static str {
        match self {
            Format::AppImage => ".AppImage",
            Format::Deb => ".deb",
            Format::Rpm => ".rpm",
            Format::WinExe => ".exe",
            Format::Msi => ".msi",
            Format::MacApp => ".app.tar.gz",
            Format::TarGz => ".tar.gz",
            // No viene en las releases: la instala la Store.
            Format::MsStore => ".msix",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s.to_lowercase().trim_start_matches('.') {
            "appimage" => Some(Format::AppImage),
            "deb" => Some(Format::Deb),
            "rpm" => Some(Format::Rpm),
            "exe" => Some(Format::WinExe),
            "msi" => Some(Format::Msi),
            "app" => Some(Format::MacApp),
            "tar.gz" | "targz" | "tar" => Some(Format::TarGz),
            _ => None,
        }
    }
}

impl ExtraDef {
    pub fn release_url(&self) -> String {
        format!("https://github.com/{}/releases/latest", self.repo)
    }

    /// ¿Publica releases? Los proyectos base y los forks no.
    pub fn has_releases(&self) -> bool {
        self.origin == Origin::App
    }

    /// Forma recomendada en este equipo: la de su sistema (en Linux con RPM, el `.rpm`); en un
    /// proyecto sin instalador, verlo en GitHub.
    pub fn primary_way(&self, sys: &SystemInfo) -> Option<&Way> {
        if !self.has_releases() {
            return self.ways.first();
        }
        let rpm = self
            .ways
            .iter()
            .find(|w| matches!(w.action, WayAction::Asset(s) if s.ends_with(".rpm")));
        match rpm {
            Some(w) if sys.os == Os::Linux && sys.pkg == PkgFamily::Rpm => Some(w),
            _ => self.ways.iter().find(|w| w.os == Some(sys.os)),
        }
    }
}

impl AppDef {
    pub fn supports(&self, sys: &SystemInfo) -> bool {
        self.oses.contains(&sys.os)
    }

    /// Su ficha de Microsoft Store, si la tiene y el equipo es Windows.
    pub fn store_for(&self, sys: &SystemInfo) -> Option<&MsStore> {
        self.store.as_ref().filter(|_| sys.os == Os::Windows)
    }

    /// Variantes que tienen sentido en este sistema operativo.
    pub fn variants(&self, sys: &SystemInfo) -> Vec<Variant> {
        if !self.gpu_variants {
            return vec![Variant::Cpu];
        }
        match (sys.os, sys.arch) {
            (Os::MacOs, Arch::Arm64) => vec![Variant::Metal, Variant::Cpu],
            (Os::MacOs, _) => vec![Variant::Cpu],
            _ => vec![Variant::Cpu, Variant::Vulkan, Variant::Cuda],
        }
    }

    /// Formatos posibles por orden de preferencia en este sistema.
    pub fn formats(&self, sys: &SystemInfo) -> Vec<Format> {
        match sys.os {
            Os::Windows => vec![Format::WinExe, Format::Msi],
            Os::MacOs => vec![Format::MacApp],
            Os::Linux => {
                let mut f = vec![Format::AppImage, Format::Deb, Format::Rpm];
                // Sin FUSE el AppImage funciona (se extrae al abrir) pero arranca más lento.
                match sys.pkg {
                    PkgFamily::Deb if !sys.fuse => f = vec![Format::Deb, Format::AppImage],
                    PkgFamily::Rpm if !sys.fuse => f = vec![Format::Rpm, Format::AppImage],
                    _ => {}
                }
                if sys.pkg != PkgFamily::Deb {
                    f.retain(|x| *x != Format::Deb);
                }
                if sys.pkg != PkgFamily::Rpm {
                    f.retain(|x| *x != Format::Rpm);
                }
                // Último recurso: sólo lo publican las apps en Rust de la suite.
                f.push(Format::TarGz);
                f
            }
            Os::Other => vec![],
        }
    }

    /// Variante recomendada para este equipo y el motivo.
    pub fn recommend_variant(&self, sys: &SystemInfo) -> (Variant, String) {
        if !self.gpu_variants {
            return (Variant::Cpu, String::new());
        }
        if sys.os == Os::MacOs {
            return if sys.arch == Arch::Arm64 {
                (
                    Variant::Metal,
                    "Apple Silicon: whisper.cpp usa la GPU con Metal.".into(),
                )
            } else {
                (Variant::Cpu, "Mac Intel: sólo hay versión CPU.".into())
            };
        }
        if let Some(n) = &sys.nvidia {
            let driver_ok = sys.nvidia_driver_major().map(|m| m >= 525).unwrap_or(false);
            if !driver_ok {
                return (
                    Variant::Vulkan,
                    format!(
                        "{} con driver {}: CUDA 12 necesita driver ≥ 525; se usa Vulkan.",
                        n.name, n.driver
                    ),
                );
            }
            if sys.os == Os::Linux && sys.pkg != PkgFamily::Deb {
                return (
                    Variant::Vulkan,
                    format!("{}: la versión CUDA de Linux sólo existe en .deb; en esta distribución se usa Vulkan.", n.name),
                );
            }
            return (
                Variant::Cuda,
                format!("{} (driver {}): la más rápida es CUDA.", n.name, n.driver),
            );
        }
        if sys.has_gpu(Vendor::Nvidia) {
            return if sys.vulkan {
                (
                    Variant::Vulkan,
                    "GPU NVIDIA sin driver propietario (nvidia-smi no responde): Vulkan.".into(),
                )
            } else {
                (
                    Variant::Cpu,
                    "GPU NVIDIA sin driver: instala el driver de NVIDIA para usar CUDA.".into(),
                )
            };
        }
        if sys.vulkan && (sys.has_gpu(Vendor::Amd) || sys.has_gpu(Vendor::Intel)) {
            let gpu = sys
                .gpus
                .iter()
                .find(|g| matches!(g.vendor, Vendor::Amd | Vendor::Intel))
                .map(|g| g.name.as_str())
                .unwrap_or("GPU");
            return (
                Variant::Vulkan,
                format!("{gpu} con Vulkan: acelera Whisper sin CUDA."),
            );
        }
        let why = if sys.gpus.is_empty() {
            "No se detectó GPU"
        } else {
            "Sin Vulkan ni CUDA disponibles"
        };
        (Variant::Cpu, format!("{why}: versión CPU."))
    }

    /// Instalador (y su firma, si existe) para el equipo, la variante y el formato pedidos.
    pub fn select_asset<'a>(
        &self,
        release: &'a Release,
        sys: &SystemInfo,
        variant: Variant,
        format: Format,
    ) -> Option<(&'a Asset, Option<&'a Asset>)> {
        let asset = match self.packaging {
            Packaging::Packager => {
                let ends: &[&str] = match (sys.os, sys.arch, format) {
                    (Os::Linux, Arch::X64, Format::AppImage) => &["_x86_64.AppImage"],
                    (Os::Linux, Arch::X64, Format::Deb) => &["_amd64.deb"],
                    (Os::Linux, Arch::Arm64, Format::AppImage) => &["_aarch64.AppImage"],
                    (Os::Linux, Arch::Arm64, Format::Deb) => &["_arm64.deb"],
                    // El .rpm de `cargo xtask dist` de IureProject (`iureproject-<v>-1.x86_64.rpm`).
                    (Os::Linux, Arch::X64, Format::Rpm) => &[".x86_64.rpm"],
                    (Os::Linux, Arch::Arm64, Format::Rpm) => &[".aarch64.rpm"],
                    (Os::Linux, Arch::X64, Format::TarGz) => &["-x86_64-linux.tar.gz"],
                    (Os::Linux, Arch::Arm64, Format::TarGz) => &["-aarch64-linux.tar.gz"],
                    (Os::Windows, Arch::Arm64, Format::WinExe) => {
                        &["_arm64-setup.exe", "_x64-setup.exe"]
                    }
                    (Os::Windows, _, Format::WinExe) => &["_x64-setup.exe"],
                    // El .msi de `cargo xtask dist` de IureProject (x64; Windows ARM lo emula).
                    (Os::Windows, _, Format::Msi) => &["-x86_64-windows.msi"],
                    // `cargo xtask dist --target macos` de IureProject: la `.app` universal en
                    // `iureproject-<v>-macos-universal.dmg`.
                    (Os::MacOs, Arch::Arm64, Format::MacApp) => {
                        &["_aarch64.dmg", "_universal.dmg", "-macos-universal.dmg"]
                    }
                    (Os::MacOs, Arch::X64, Format::MacApp) => {
                        &["_x64.dmg", "_universal.dmg", "-macos-universal.dmg"]
                    }
                    _ => return None,
                };
                ends.iter()
                    .find_map(|e| release.assets.iter().find(|a| a.name.ends_with(e)))?
            }
            Packaging::Tauri | Packaging::Inno => {
                let suffix = match variant {
                    Variant::Cuda => "-cuda",
                    Variant::Vulkan => "-vulkan",
                    Variant::Cpu | Variant::Metal => "",
                };
                let platforms: &[&str] = match (sys.os, sys.arch) {
                    (Os::Linux, Arch::X64) => &["linux-x64"],
                    (Os::Windows, Arch::X64) => &["windows-x64"],
                    // Windows ARM ejecuta binarios x64 emulados.
                    (Os::Windows, Arch::Arm64) => &["windows-x64"],
                    (Os::MacOs, Arch::Arm64) if variant == Variant::Metal => &["macos-arm64"],
                    (Os::MacOs, Arch::Arm64) => &["macos-universal", "macos-arm64"],
                    (Os::MacOs, Arch::X64) => &["macos-x64", "macos-universal"],
                    _ => return None,
                };
                platforms
                    .iter()
                    .find_map(|p| {
                        let end = format!("-{p}{suffix}{}", format.ext());
                        release.assets.iter().find(|a| a.name.ends_with(&end))
                    })
                    .or_else(|| {
                        // IureVoz 0.2.x sólo publicó el .deb de cargo-deb (`_amd64.deb`).
                        let viejo = self.packaging == Packaging::Inno
                            && (sys.os, sys.arch, format) == (Os::Linux, Arch::X64, Format::Deb);
                        viejo
                            .then(|| {
                                release
                                    .assets
                                    .iter()
                                    .find(|a| a.name.ends_with("_amd64.deb"))
                            })
                            .flatten()
                    })?
            }
        };
        let sig_name = format!("{}.sig", asset.name);
        let sig = release.assets.iter().find(|a| a.name == sig_name);
        Some((asset, sig))
    }

    /// Primer formato disponible en la release para esta variante.
    pub fn best_format(
        &self,
        release: &Release,
        sys: &SystemInfo,
        variant: Variant,
    ) -> Option<Format> {
        self.formats(sys)
            .into_iter()
            .find(|f| self.select_asset(release, sys, variant, *f).is_some())
    }

    pub fn release_url(&self) -> String {
        format!("https://github.com/{}/releases", self.repo)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system::{Gpu, Nvidia};

    fn release(app: &str, ver: &str, plats: &[&str]) -> Release {
        let assets = plats
            .iter()
            .flat_map(|p| {
                let name = format!("{app}_{ver}_{p}");
                [name.clone(), format!("{name}.sig")]
            })
            .map(|name| Asset {
                size: 1,
                browser_download_url: String::new(),
                url: String::new(),
                name,
            })
            .collect();
        Release {
            tag_name: format!("v{ver}"),
            html_url: String::new(),
            body: None,
            published_at: None,
            assets,
        }
    }

    fn transcribe_release() -> Release {
        release(
            "IureTranscribe",
            "0.8.2",
            &[
                "1-windows-x64.exe",
                "1-windows-x64.msi",
                "1-windows-x64-cuda.exe",
                "1-windows-x64-vulkan.exe",
                "2-macos-arm64.app.tar.gz",
                "2-macos-arm64.dmg",
                "2-macos-x64.app.tar.gz",
                "3-linux-x64.AppImage",
                "3-linux-x64.deb",
                "3-linux-x64.rpm",
                "3-linux-x64-vulkan.AppImage",
                "3-linux-x64-vulkan.deb",
                "3-linux-x64-cuda.deb",
            ],
        )
    }

    fn sys(os: Os, arch: Arch) -> SystemInfo {
        SystemInfo {
            os,
            arch,
            os_name: String::new(),
            pkg: PkgFamily::Deb,
            desktop: String::new(),
            session: String::new(),
            cpu: String::new(),
            cores: 8,
            avx2: Some(true),
            ram_gb: Some(16.0),
            gpus: vec![],
            nvidia: None,
            vulkan: false,
            fuse: true,
        }
    }

    fn pick(app: &str, r: &Release, s: &SystemInfo, v: Variant, f: Format) -> Option<String> {
        find(app)
            .unwrap()
            .select_asset(r, s, v, f)
            .map(|(a, _)| a.name.clone())
    }

    #[test]
    fn picks_transcribe_variants() {
        let r = transcribe_release();
        let linux = sys(Os::Linux, Arch::X64);
        assert_eq!(
            pick("iuretranscribe", &r, &linux, Variant::Cpu, Format::AppImage).unwrap(),
            "IureTranscribe_0.8.2_3-linux-x64.AppImage"
        );
        assert_eq!(
            pick(
                "iuretranscribe",
                &r,
                &linux,
                Variant::Vulkan,
                Format::AppImage
            )
            .unwrap(),
            "IureTranscribe_0.8.2_3-linux-x64-vulkan.AppImage"
        );
        assert!(pick(
            "iuretranscribe",
            &r,
            &linux,
            Variant::Cuda,
            Format::AppImage
        )
        .is_none());
        let app = find("iuretranscribe").unwrap();
        assert_eq!(
            app.best_format(&r, &linux, Variant::Cuda),
            Some(Format::Deb)
        );
        let win = sys(Os::Windows, Arch::X64);
        assert_eq!(
            pick("iuretranscribe", &r, &win, Variant::Cuda, Format::WinExe).unwrap(),
            "IureTranscribe_0.8.2_1-windows-x64-cuda.exe"
        );
        let mac = sys(Os::MacOs, Arch::Arm64);
        assert_eq!(
            pick("iuretranscribe", &r, &mac, Variant::Metal, Format::MacApp).unwrap(),
            "IureTranscribe_0.8.2_2-macos-arm64.app.tar.gz"
        );
        // La firma acompaña al instalador.
        let (_, sig) = app
            .select_asset(&r, &win, Variant::Vulkan, Format::WinExe)
            .unwrap();
        assert_eq!(
            sig.unwrap().name,
            "IureTranscribe_0.8.2_1-windows-x64-vulkan.exe.sig"
        );
    }

    #[test]
    fn picks_universal_mac_and_cargo_deb() {
        let r = release(
            "iureditor",
            "1.13.0",
            &["2-macos-universal.app.tar.gz", "3-linux-x64.AppImage"],
        );
        assert_eq!(
            pick(
                "iureditor",
                &r,
                &sys(Os::MacOs, Arch::X64),
                Variant::Cpu,
                Format::MacApp
            )
            .unwrap(),
            "iureditor_1.13.0_2-macos-universal.app.tar.gz"
        );
        assert_eq!(
            pick(
                "iureditor",
                &r,
                &sys(Os::MacOs, Arch::Arm64),
                Variant::Cpu,
                Format::MacApp
            )
            .unwrap(),
            "iureditor_1.13.0_2-macos-universal.app.tar.gz"
        );
        // IureVoz 0.2.x: sólo el .deb de cargo-deb.
        let voz = Release {
            tag_name: "v0.2.1".into(),
            html_url: String::new(),
            body: None,
            published_at: None,
            assets: vec![Asset {
                name: "iurevoz_0.2.1-1_amd64.deb".into(),
                size: 1,
                browser_download_url: String::new(),
                url: String::new(),
            }],
        };
        assert!(pick(
            "iurevoz",
            &voz,
            &sys(Os::Linux, Arch::X64),
            Variant::Cpu,
            Format::Deb
        )
        .is_some());
        assert!(pick(
            "iurevoz",
            &voz,
            &sys(Os::Windows, Arch::X64),
            Variant::Cpu,
            Format::WinExe
        )
        .is_none());
    }

    /// Nombres que publica el flujo de releases de IureVoz (cargo-deb, generate-rpm, Inno, WiX).
    #[test]
    fn picks_iurevoz() {
        let assets = [
            "IureVoz-0.3.0-linux-x64.deb",
            "IureVoz-0.3.0-linux-x64.rpm",
            "IureVoz-0.3.0-windows-x64.exe",
            "IureVoz-0.3.0-windows-x64.msi",
            "IureVoz-0.3.0-windows-x64.zip",
            "IureVoz-0.3.0-macos-universal.dmg",
            "IureVoz-0.3.0-macos-universal.app.tar.gz",
            "SHA256SUMS",
        ];
        let r = Release {
            tag_name: "v0.3.0".into(),
            html_url: String::new(),
            body: None,
            published_at: None,
            assets: assets
                .iter()
                .map(|n| Asset {
                    name: n.to_string(),
                    size: 1,
                    browser_download_url: String::new(),
                    url: String::new(),
                })
                .collect(),
        };
        let n = |os, arch, f| pick("iurevoz", &r, &sys(os, arch), Variant::Cpu, f);
        assert_eq!(
            n(Os::Linux, Arch::X64, Format::Deb).unwrap(),
            "IureVoz-0.3.0-linux-x64.deb"
        );
        assert_eq!(
            n(Os::Linux, Arch::X64, Format::Rpm).unwrap(),
            "IureVoz-0.3.0-linux-x64.rpm"
        );
        assert_eq!(
            n(Os::Windows, Arch::X64, Format::WinExe).unwrap(),
            "IureVoz-0.3.0-windows-x64.exe"
        );
        assert!(n(Os::Linux, Arch::X64, Format::AppImage).is_none());
        // la misma app universal en Apple Silicon y en Intel
        for arch in [Arch::Arm64, Arch::X64] {
            assert!(find("iurevoz").unwrap().supports(&sys(Os::MacOs, arch)));
            assert_eq!(
                n(Os::MacOs, arch, Format::MacApp).unwrap(),
                "IureVoz-0.3.0-macos-universal.app.tar.gz"
            );
        }
    }

    /// Nombres que publica `cargo xtask package` de IureDesk (esquema de Tauri).
    #[test]
    fn picks_iuredesk() {
        let r = release(
            "IureDesk",
            "0.1.0-alpha.1",
            &[
                "-linux-x64.AppImage",
                "-linux-x64.deb",
                "-windows-x64.exe",
                "-macos-arm64.app.tar.gz",
                "-macos-arm64.dmg",
                "-macos-x64.app.tar.gz",
            ],
        );
        let n = |os, arch, f| pick("iuredesk", &r, &sys(os, arch), Variant::Cpu, f);
        let v = "IureDesk_0.1.0-alpha.1_";
        assert_eq!(
            n(Os::Linux, Arch::X64, Format::AppImage).unwrap(),
            format!("{v}-linux-x64.AppImage")
        );
        assert_eq!(
            n(Os::Linux, Arch::X64, Format::Deb).unwrap(),
            format!("{v}-linux-x64.deb")
        );
        assert_eq!(
            n(Os::Windows, Arch::X64, Format::WinExe).unwrap(),
            format!("{v}-windows-x64.exe")
        );
        assert_eq!(
            n(Os::MacOs, Arch::Arm64, Format::MacApp).unwrap(),
            format!("{v}-macos-arm64.app.tar.gz")
        );
        assert_eq!(
            n(Os::MacOs, Arch::X64, Format::MacApp).unwrap(),
            format!("{v}-macos-x64.app.tar.gz")
        );
        let app = find("iuredesk").unwrap();
        let (_, sig) = app
            .select_asset(
                &r,
                &sys(Os::Linux, Arch::X64),
                Variant::Cpu,
                Format::AppImage,
            )
            .unwrap();
        assert_eq!(sig.unwrap().name, format!("{v}-linux-x64.AppImage.sig"));
        assert!(app.pubkey.is_some());
    }

    /// Lo que publica hoy `cargo xtask dist` de IureProject (Linux, Windows y macOS).
    #[test]
    fn picks_iureproject_dist() {
        let v = "0.2.0-alpha.24";
        let names = [
            format!("iureproject-{v}-x86_64-linux.tar.gz"),
            "iureproject_0.2.0.alpha.24_amd64.deb".to_string(),
            "iureproject-0.2.0.alpha.24-1.x86_64.rpm".to_string(),
            format!("iureproject-{v}-x86_64-windows.zip"),
            format!("iureproject-{v}-x86_64-windows.msi"),
            format!("iureproject-{v}-macos-universal.zip"),
            format!("iureproject-{v}-macos-universal.dmg"),
            "SHA256SUMS".to_string(),
        ];
        let r = Release {
            tag_name: format!("v{v}"),
            html_url: String::new(),
            body: None,
            published_at: None,
            assets: names
                .iter()
                .map(|n| Asset {
                    name: n.clone(),
                    size: 1,
                    browser_download_url: String::new(),
                    url: String::new(),
                })
                .collect(),
        };
        let p = |s: &SystemInfo, f| pick("iureproject", &r, s, Variant::Cpu, f);
        let linux = sys(Os::Linux, Arch::X64);
        assert_eq!(
            p(&linux, Format::Rpm).unwrap(),
            "iureproject-0.2.0.alpha.24-1.x86_64.rpm"
        );
        assert_eq!(
            p(&linux, Format::Deb).unwrap(),
            "iureproject_0.2.0.alpha.24_amd64.deb"
        );
        assert!(p(&linux, Format::AppImage).is_none());
        for arch in [Arch::Arm64, Arch::X64] {
            assert_eq!(
                p(&sys(Os::MacOs, arch), Format::MacApp).unwrap(),
                format!("iureproject-{v}-macos-universal.dmg")
            );
        }
        assert!(find("iureproject")
            .unwrap()
            .supports(&sys(Os::MacOs, Arch::Arm64)));
    }

    #[test]
    fn picks_packager_assets() {
        let names = [
            "iureproject-0.3.0-x86_64-linux.tar.gz",
            "iureproject_0.3.0_amd64.deb",
            "iureproject_0.3.0_x86_64.AppImage",
            "iureproject_0.3.0_x64-setup.exe",
            "iureproject-0.3.0-x86_64-windows.msi",
            "iureproject-0.3.0-x86_64-windows.zip",
            "IureProject_0.3.0_aarch64.dmg",
            "IureProject_0.3.0_x64.dmg",
            "SHA256SUMS",
        ];
        let r = Release {
            tag_name: "v0.3.0".into(),
            html_url: String::new(),
            body: None,
            published_at: None,
            assets: names
                .iter()
                .map(|n| Asset {
                    name: n.to_string(),
                    size: 1,
                    browser_download_url: String::new(),
                    url: String::new(),
                })
                .collect(),
        };
        let linux = sys(Os::Linux, Arch::X64);
        let p = |s: &SystemInfo, f| pick("iureproject", &r, s, Variant::Cpu, f);
        assert_eq!(
            p(&linux, Format::AppImage).unwrap(),
            "iureproject_0.3.0_x86_64.AppImage"
        );
        assert_eq!(
            p(&linux, Format::Deb).unwrap(),
            "iureproject_0.3.0_amd64.deb"
        );
        assert!(p(&linux, Format::Rpm).is_none());
        let win = sys(Os::Windows, Arch::Arm64);
        assert_eq!(
            p(&win, Format::WinExe).unwrap(),
            "iureproject_0.3.0_x64-setup.exe"
        );
        assert_eq!(
            p(&sys(Os::Windows, Arch::X64), Format::Msi).unwrap(),
            "iureproject-0.3.0-x86_64-windows.msi"
        );
        assert_eq!(Format::parse(".msi"), Some(Format::Msi));
        let mac = sys(Os::MacOs, Arch::Arm64);
        assert_eq!(
            p(&mac, Format::MacApp).unwrap(),
            "IureProject_0.3.0_aarch64.dmg"
        );
        let mac = sys(Os::MacOs, Arch::X64);
        assert_eq!(
            p(&mac, Format::MacApp).unwrap(),
            "IureProject_0.3.0_x64.dmg"
        );
        assert_eq!(
            p(&linux, Format::TarGz).unwrap(),
            "iureproject-0.3.0-x86_64-linux.tar.gz"
        );
        // IureProject sólo publica el .tar.gz de `cargo xtask dist`.
        let mut r = r.clone();
        r.assets.retain(|a| a.name.ends_with(".tar.gz"));
        for a in &mut r.assets {
            a.name = "iureproject-0.2.0-x86_64-linux.tar.gz".into();
        }
        let app = find("iureproject").unwrap();
        assert_eq!(
            app.best_format(&r, &linux, Variant::Cpu),
            Some(Format::TarGz)
        );
        assert!(app
            .best_format(&r, &sys(Os::Windows, Arch::X64), Variant::Cpu)
            .is_none());
    }

    #[test]
    fn recommends_by_hardware() {
        let app = find("iuretranscribe").unwrap();
        let mut s = sys(Os::Linux, Arch::X64);
        assert_eq!(app.recommend_variant(&s).0, Variant::Cpu);
        s.vulkan = true;
        s.gpus = vec![Gpu {
            vendor: Vendor::Amd,
            name: "Radeon RX 7600".into(),
        }];
        assert_eq!(app.recommend_variant(&s).0, Variant::Vulkan);
        s.gpus.push(Gpu {
            vendor: Vendor::Nvidia,
            name: "RTX 4070".into(),
        });
        s.nvidia = Some(Nvidia {
            name: "RTX 4070".into(),
            driver: "570.86".into(),
            vram_mb: Some(12282),
        });
        assert_eq!(app.recommend_variant(&s).0, Variant::Cuda);
        s.pkg = PkgFamily::Rpm;
        assert_eq!(app.recommend_variant(&s).0, Variant::Vulkan);
        s.pkg = PkgFamily::Deb;
        s.nvidia.as_mut().unwrap().driver = "470.256".into();
        assert_eq!(app.recommend_variant(&s).0, Variant::Vulkan);
        assert_eq!(
            app.recommend_variant(&sys(Os::MacOs, Arch::Arm64)).0,
            Variant::Metal
        );
    }
}
