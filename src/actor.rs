use prost::Message;

use crate::lib::{Config, Error, proto::options::Format};

pub mod proto {
    include!(concat!(env!("OUT_DIR"), "/valhalla.rs"));
}

#[allow(clippy::needless_lifetimes)] // clippy goes nuts with cxx
#[cxx::bridge]
mod ffi {
    /// Helper struct to provide an access to C++'s buffer with serialized response data.
    struct Response {
        /// Raw response data, either a JSON string or binary data.
        data: UniquePtr<CxxString>,
        /// [`options::Format`] format of the response.
        format: i32,
    }

    unsafe extern "C++" {
        include!("valhalla/src/actor.hpp");

        #[namespace = "boost::property_tree"]
        type ptree = crate::config::ffi::ptree;

        type Actor;
        fn new_actor(config: &ptree) -> Result<UniquePtr<Actor>>;
        // All methods accept [`Options`] object serialized as a byte slice.
        fn route(self: Pin<&mut Actor>, request: &[u8]) -> Result<Response>;
        fn locate(self: Pin<&mut Actor>, request: &[u8]) -> Result<Response>;
        fn matrix(self: Pin<&mut Actor>, request: &[u8]) -> Result<Response>;
        fn optimized_route(self: Pin<&mut Actor>, request: &[u8]) -> Result<Response>;
        fn isochrone(self: Pin<&mut Actor>, request: &[u8]) -> Result<Response>;
        fn trace_route(self: Pin<&mut Actor>, request: &[u8]) -> Result<Response>;
        fn trace_attributes(self: Pin<&mut Actor>, request: &[u8]) -> Result<Response>;
        fn transit_available(self: Pin<&mut Actor>, request: &[u8]) -> Result<Response>;
        fn expansion(self: Pin<&mut Actor>, request: &[u8]) -> Result<Response>;
        fn centroid(self: Pin<&mut Actor>, request: &[u8]) -> Result<Response>;
        fn status(self: Pin<&mut Actor>, request: &[u8]) -> Result<Response>;
    }
}

// Safety: `ffi::Actor` doesn't hold any reference to the shared state and all its methods require
// a mutable reference to `self`, so stronger borrowing rules apply here, preventing using mutable
// methods concurrently.
unsafe impl Send for ffi::Actor {}
unsafe impl Sync for ffi::Actor {}

/// Valhalla natively supports multiple response formats, such as JSON, OSRM-like JSON, PBF, and others.
/// This format is specified on per-request basis using [`Options`] `format` field, selecting one of the
/// [`proto::options::Format`] options.
///
/// It is worth noting that at the moment not every endpoint supports all of the formats. For example,
/// [`Actor::locate()`] will always return a Valhalla JSON response regardless of the `format` field in the request.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum Response {
    /// JSON string response in either Valhalla or OSRM format.
    ///
    /// The JSON structure depends on which format was requested:
    /// - [`proto::options::Format::Json`] returns Valhalla-native JSON
    /// - [`proto::options::Format::Osrm`] returns OSRM-compatible JSON
    ///
    /// This is also the fallback format for most endpoints when other formats
    /// are not supported, like in the case of [`Actor::locate()`] that always
    /// returns a Valhalla JSON response.
    Json(String),
    /// Binary response for specialized formats.
    ///
    /// Currently used for:
    /// - GPX files (XML format for GPS data)
    /// - GeoTIFF files (raster geographic data)
    ///
    /// The actual format depends on the request and endpoint capabilities.
    Other(Vec<u8>),
}

impl From<ffi::Response> for Response {
    fn from(response: ffi::Response) -> Self {
        if response.format == Format::Json as i32 || response.format == Format::Osrm as i32 {
            Response::Json(String::from_utf8_lossy(response.data.as_bytes()).into_owned())
        } else {
            Response::Other(response.data.as_bytes().to_owned())
        }
    }
}

/// High-level interface to interact with [Valhalla's API](https://valhalla.github.io/valhalla/api/).
/// On contrary to the Valhalla REST and C++ APIs, this interface is designed to be used with [`Options`] only,
/// to avoid unnecessary conversions and to provide a strongly typed interface.
#[derive(uniffi::Object)]
pub struct Actor {
    inner: std::sync::Mutex<cxx::UniquePtr<ffi::Actor>>,
    /// Buffer to reuse memory for encoded requests.
    buffer: std::sync::Mutex<Vec<u8>>,
}

impl Actor {
    const INPUT_BUFFER_SIZE: usize = 1024; // 1 KiB is more than enough for most requests.
}

/// ```rust
/// let Ok(config) = valhalla::Config::from_file("path/to/config.json") else {
///     return; // Handle error appropriately
/// };
/// let actor = valhalla::Actor::new(&config);
/// ```
#[uniffi::export]
pub fn new(config: &str) -> Result<Actor, Error> {
    let config = Config::from_json(config)?;
    Ok(Actor {
        inner: std::sync::Mutex::new(ffi::new_actor(config.inner())?),
        buffer: std::sync::Mutex::new(Vec::with_capacity(Actor::INPUT_BUFFER_SIZE)),
    })
}

#[uniffi::export]
impl Actor {
    /// Calculates a route between locations.
    pub fn route(&self, request: &Vec<u8>) -> Result<Response, Error> {
        self.act(ffi::Actor::route, &request)
    }

    /// Finds the nearest roads and intersections to input coordinates. Always returns a Valhalla JSON response.
    pub fn locate(&self, request: &Vec<u8>) -> Result<Response, Error> {
        self.act(ffi::Actor::locate, &request)
    }

    /// Computes a time-distance matrix between sources and targets.
    pub fn matrix(&self, request: &Vec<u8>) -> Result<Response, Error> {
        self.act(ffi::Actor::matrix, &request)
    }

    /// Solves the traveling salesman problem for multiple locations.
    pub fn optimized_route(&self, request: &Vec<u8>) -> Result<Response, Error> {
        self.act(ffi::Actor::optimized_route, &request)
    }

    /// Computes areas reachable within specified time or distance intervals.
    pub fn isochrone(&self, request: &Vec<u8>) -> Result<Response, Error> {
        self.act(ffi::Actor::isochrone, &request)
    }

    /// Map-matches a GPS trace to roads and returns a route with turn-by-turn directions.
    pub fn trace_route(&self, request: &Vec<u8>) -> Result<Response, Error> {
        self.act(ffi::Actor::trace_route, &request)
    }

    /// Map-matches a GPS trace and returns detailed edge attributes along the path.
    pub fn trace_attributes(&self, request: &Vec<u8>) -> Result<Response, Error> {
        self.act(ffi::Actor::trace_attributes, &request)
    }

    /// Checks if transit/public transportation is available at given locations.
    pub fn transit_available(&self, request: &Vec<u8>) -> Result<Response, Error> {
        self.act(ffi::Actor::transit_available, &request)
    }

    /// Returns a GeoJSON representation of graph traversal for visualization.
    pub fn expansion(&self, request: &Vec<u8>) -> Result<Response, Error> {
        self.act(ffi::Actor::expansion, &request)
    }

    /// Finds the least cost convergence point from multiple locations.
    pub fn centroid(&self, request: &Vec<u8>) -> Result<Response, Error> {
        self.act(ffi::Actor::centroid, &request)
    }

    /// Returns status information about the Valhalla instance and loaded tileset.
    pub fn status(&self, request: &Vec<u8>) -> Result<Response, Error> {
        self.act(ffi::Actor::status, &request)
    }
}

impl Actor {
    /// Generic helper function to process request encoding, calling the endpoint and handling cleanup.
    fn act<F>(&self, action_fn: F, request: &Vec<u8>) -> Result<Response, Error>
    where
        F: for<'a> Fn(
            std::pin::Pin<&'a mut ffi::Actor>,
            &'a [u8],
        ) -> Result<ffi::Response, cxx::Exception>,
    {
        let mut actor = self.inner.lock().unwrap();
        let mut buffer = self.buffer.lock().unwrap();

        buffer.clear();
        buffer.reserve(request.encoded_len());
        request.encode_raw(&mut *buffer);

        let result = action_fn(actor.as_mut().unwrap(), &buffer);

        // Single huge request can lead to excessive memory usage, let's keep it manageable.
        if buffer.capacity() > Self::INPUT_BUFFER_SIZE {
            *buffer = Vec::with_capacity(Self::INPUT_BUFFER_SIZE);
        }

        Ok(Response::from(result?))
    }
}
