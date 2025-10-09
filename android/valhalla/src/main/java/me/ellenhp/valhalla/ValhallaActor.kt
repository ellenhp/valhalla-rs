package me.ellenhp.valhalla

import uniffi.valhalla.Actor
import uniffi.valhalla.Response

/**
 * High-level interface to interact with [Valhalla's API](https://valhalla.github.io/valhalla/api/).
 * This wrapper provides convenient JSON-based methods for all Valhalla endpoints,
 * hiding the FFI implementation details.
 */
@Suppress("unused")
class ValhallaActor(private val inner: Actor) {

    /**
     * Calculates a route between locations.
     */
    fun route(request: String): Response {
        return inner.route(request.toByteArray(Charsets.UTF_8))
    }

    /**
     * Finds the least cost convergence point from multiple locations.
     */
    fun centroid(request: String): Response {
        return inner.centroid(request.toByteArray(Charsets.UTF_8))
    }

    /**
     * Returns a GeoJSON representation of graph traversal for visualization.
     */
    fun expansion(request: String): Response {
        return inner.expansion(request.toByteArray(Charsets.UTF_8))
    }

    /**
     * Computes areas reachable within specified time or distance intervals.
     */
    fun isochrone(request: String): Response {
        return inner.isochrone(request.toByteArray(Charsets.UTF_8))
    }

    /**
     * Finds the nearest roads and intersections to input coordinates. Always returns a Valhalla JSON response.
     */
    fun locate(request: String): Response {
        return inner.locate(request.toByteArray(Charsets.UTF_8))
    }

    /**
     * Computes a time-distance matrix between sources and targets.
     */
    fun matrix(request: String): Response {
        return inner.matrix(request.toByteArray(Charsets.UTF_8))
    }

    /**
     * Solves the traveling salesman problem for multiple locations.
     */
    fun optimizedRoute(request: String): Response {
        return inner.optimizedRoute(request.toByteArray(Charsets.UTF_8))
    }

    /**
     * Returns status information about the Valhalla instance and loaded tileset.
     */
    fun status(request: String): Response {
        return inner.status(request.toByteArray(Charsets.UTF_8))
    }

    /**
     * Map-matches a GPS trace and returns detailed edge attributes along the path.
     */
    fun traceAttributes(request: String): Response {
        return inner.traceAttributes(request.toByteArray(Charsets.UTF_8))
    }

    /**
     * Map-matches a GPS trace to roads and returns a route with turn-by-turn directions.
     */
    fun traceRoute(request: String): Response {
        return inner.traceRoute(request.toByteArray(Charsets.UTF_8))
    }

    /**
     * Checks if transit/public transportation is available at given locations.
     */
    fun transitAvailable(request: String): Response {
        return inner.transitAvailable(request.toByteArray(Charsets.UTF_8))
    }

    companion object {
        fun new(config: String): ValhallaActor {
            return ValhallaActor(uniffi.valhalla.new(config))
        }
    }
}