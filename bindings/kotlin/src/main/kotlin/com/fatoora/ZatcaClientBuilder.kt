package com.fatoora

import java.time.Duration

/**
 * Settings for a client, for Java. Everything you do not set keeps its default. In Kotlin,
 * pass the settings to [ZatcaClient.create] instead.
 *
 * The builder uses its [Config] until [build] returns, so close that afterwards. The
 * builder itself has nothing to close.
 */
class ZatcaClientBuilder private constructor(private val config: Config) {
    private var timeoutMs: UInt? = null
    private var connectTimeoutMs: UInt? = null
    private var maxResponseBytes: UInt? = null
    private var endpoint: String? = null
    private var proxy: String? = null
    private var useProxy = true
    private var disableSandboxClearance = false

    companion object {
        // Kotlin has named arguments for this, so its compiler does not offer the function.
        /** Start with the defaults, for the environment of [config]. */
        @Suppress("NEWER_VERSION_IN_SINCE_KOTLIN")
        @SinceKotlin("999.9")
        @JvmStatic
        fun create(config: Config): ZatcaClientBuilder = ZatcaClientBuilder(config)
    }

    /**
     * Limit each whole request, from connecting until the response is read. After a
     * timeout ZATCA may still have processed it. The default is 60 seconds.
     * The timeout is rounded up to whole milliseconds.
     *
     * @throws IllegalArgumentException if [timeout] is zero, negative, or longer
     *   than 4294967.295 seconds.
     */
    fun setTimeout(timeout: Duration): ZatcaClientBuilder = apply { timeoutMs = timeoutMillis(timeout) }

    /**
     * Limit making a connection, with the DNS lookup and the TLS handshake. It counts
     * towards the timeout of the request. The default is 10 seconds.
     * The timeout is rounded up to whole milliseconds.
     *
     * @throws IllegalArgumentException if [timeout] is zero, negative, or longer
     *   than 4294967.295 seconds.
     */
    fun setConnectTimeout(timeout: Duration): ZatcaClientBuilder = apply { connectTimeoutMs = timeoutMillis(timeout, "connectTimeout") }

    /**
     * Limit the size of a response. Reading stops at the limit, and the request throws a
     * [NetworkException]. The default is 16 MiB.
     *
     * @throws IllegalArgumentException if [bytes] is not from 1 to 4294967295.
     */
    fun setMaxResponseBytes(bytes: Long): ZatcaClientBuilder = apply { maxResponseBytes = responseLimit(bytes) }

    /**
     * Send the requests, with the credentials and invoices in them, to another address: a
     * test server, or a gateway that you are allowed to use. A production client only
     * takes an `https` address, or `http` to this machine.
     */
    fun setEndpoint(url: String): ZatcaClientBuilder = apply { endpoint = url }

    /**
     * Send every request through this HTTP proxy, whatever the proxy settings of the
     * system are. The URL can have a user name and password. A production client does not
     * take a proxy together with an `http` endpoint.
     */
    fun setProxy(url: String): ZatcaClientBuilder = apply {
        proxy = url
        useProxy = true
    }

    /** Connect directly, and ignore the proxy settings of the system. */
    fun disableProxy(): ZatcaClientBuilder = apply { useProxy = false }

    /**
     * Make the sandbox answer every clearance as if ZATCA had disabled clearance, to try
     * what your application does then. It changes nothing at ZATCA, and [build] refuses it
     * for simulation and production.
     */
    fun disableSandboxClearance(): ZatcaClientBuilder = apply { disableSandboxClearance = true }

    /**
     * Create the client. The builder can be used again.
     *
     * @throws InvalidInputException if the endpoint or the proxy cannot be used, or after
     *   [disableSandboxClearance] for simulation or production.
     */
    fun build(): ZatcaClient =
        createClient(config, timeoutMs, connectTimeoutMs, maxResponseBytes, endpoint, proxy, useProxy,
            disableSandboxClearance)
}

/** Creates a client through the native builder. Null keeps a default. */
internal fun createClient(
    config: Config,
    timeoutMs: UInt?,
    connectTimeoutMs: UInt?,
    maxResponseBytes: UInt?,
    endpoint: String?,
    proxy: String?,
    useProxy: Boolean,
    disableSandboxClearance: Boolean,
): ZatcaClient = nativeCall(listOf(config)) {
    val builder = com.fatoora.raw.ZatcaClientBuilder.new_(config.raw)
    builder.owned = false
    try {
        timeoutMs?.let { unwrap(builder.setTimeout(it)) }
        connectTimeoutMs?.let { unwrap(builder.setConnectTimeout(it)) }
        maxResponseBytes?.let { unwrap(builder.setMaxResponseBytes(it)) }
        endpoint?.let { unwrap(builder.setEndpoint(checkedText(it))) }
        if (!useProxy) unwrap(builder.disableProxy())
        else proxy?.let { unwrap(builder.setProxy(checkedText(it))) }
        if (disableSandboxClearance) unwrap(builder.disableSandboxClearance())
        ZatcaClient(unwrap(builder.build()))
    } finally {
        com.fatoora.raw.ZatcaClientBuilder.lib.fatoora_ZatcaClientBuilder_destroy(builder.handle)
    }
}
