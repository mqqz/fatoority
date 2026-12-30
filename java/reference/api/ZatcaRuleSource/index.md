[All types](https://docs.fatoority.com/java/reference/api/)

# ZatcaRuleSource

Source: https://docs.fatoority.com/java/reference/api/ZatcaRuleSource/

Pinned upstream rule source of a business-rule stage.

```java
class ZatcaRuleSource implements AutoCloseable
```

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `getStylesheet`

```java
String getStylesheet()
```

File name of the upstream rule stylesheet.

### `getSha256`

```java
String getSha256()
```

Hex SHA-256 digest of the pinned stylesheet.
