[All types](https://docs.fatoority.com/java/reference/api/)

# ValidationMessage

Source: https://docs.fatoority.com/java/reference/api/ValidationMessage/

One message in a ZATCA response.

```java
class ValidationMessage implements AutoCloseable
```

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `getMessageType`

```java
MessageType getMessageType()
```

The parsed message `type`, or null when the message has none.

### `getMessageTypeRaw`

```java
String getMessageTypeRaw()
```

The message `type` exactly as ZATCA sent it, or null when absent.

### `getCode`

```java
String getCode()
```

### `getCategory`

```java
String getCategory()
```

### `getMessage`

```java
String getMessage()
```

### `getStatus`

```java
ValidationStatus getStatus()
```

The parsed message `status`, or null when the message has none.

### `getStatusRaw`

```java
String getStatusRaw()
```

The message `status` exactly as ZATCA sent it, or null when absent.
