[All types](https://docs.fatoority.com/java/reference/api/)

# ZatcaClientBuilder

Source: https://docs.fatoority.com/java/reference/api/ZatcaClientBuilder/

Settings for a client, for Java. Everything you do not set keeps its default. In Kotlin, pass the settings to `ZatcaClient.create` instead.

The builder uses its `Config` until `build` returns, so close that afterwards. The builder itself has nothing to close.

## Create

### `create`

```java
static ZatcaClientBuilder create(Config config)
```

Start with the defaults, for the environment of `config`.

## Methods

### `setTimeout`

```java
ZatcaClientBuilder setTimeout(Duration timeout)
```

Limit each whole request, from connecting until the response is read. After a timeout ZATCA may still have processed it. The default is 60 seconds. The timeout is rounded up to whole milliseconds.

Throws `IllegalArgumentException` if `timeout` is zero, negative, or longer   than 4294967.295 seconds.

### `setConnectTimeout`

```java
ZatcaClientBuilder setConnectTimeout(Duration timeout)
```

Limit making a connection, with the DNS lookup and the TLS handshake. It counts towards the timeout of the request. The default is 10 seconds. The timeout is rounded up to whole milliseconds.

Throws `IllegalArgumentException` if `timeout` is zero, negative, or longer   than 4294967.295 seconds.

### `setMaxResponseBytes`

```java
ZatcaClientBuilder setMaxResponseBytes(long bytes)
```

Limit the size of a response. Reading stops at the limit, and the request throws a `NetworkException`. The default is 16 MiB.

Throws `IllegalArgumentException` if `bytes` is not from 1 to 4294967295.

### `setEndpoint`

```java
ZatcaClientBuilder setEndpoint(String url)
```

Send the requests, with the credentials and invoices in them, to another address: a test server, or a gateway that you are allowed to use. A production client only takes an `https` address, or `http` to this machine.

### `setProxy`

```java
ZatcaClientBuilder setProxy(String url)
```

Send every request through this HTTP proxy, whatever the proxy settings of the system are. The URL can have a user name and password. A production client does not take a proxy together with an `http` endpoint.

### `disableProxy`

```java
ZatcaClientBuilder disableProxy()
```

Connect directly, and ignore the proxy settings of the system.

### `disableSandboxClearance`

```java
ZatcaClientBuilder disableSandboxClearance()
```

Make the sandbox answer every clearance as if ZATCA had disabled clearance, to try what your application does then. It changes nothing at ZATCA, and `build` refuses it for simulation and production.

### `build`

```java
ZatcaClient build()
```

Create the client. The builder can be used again.

Throws `InvalidInputException` if the endpoint or the proxy cannot be used, or after   `disableSandboxClearance` for simulation or production.
