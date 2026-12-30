[All types](https://docs.fatoority.com/java/reference/api/)

# ValidationMessageData

Source: https://docs.fatoority.com/java/reference/api/ValidationMessageData/

One message from ZATCA's checks.

Plain data copied from `ValidationMessage`, with nothing to close.

## Methods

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

The rule or error code, such as `BR-KSA-98`.

### `getCategory`

```java
String getCategory()
```

The check that produced the message.

### `getMessage`

```java
String getMessage()
```

The text.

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
