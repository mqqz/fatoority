[All types](https://docs.fatoority.com/java/reference/api/)

# Config

Source: https://docs.fatoority.com/java/reference/api/Config/

Selects the ZATCA environment.

```java
class Config implements AutoCloseable
```

## Create

### `create`

```java
static Config create(Environment env)
```

## Methods

### `close`

```java
void close()
```

Release the native object. Safe to call twice.

### `getEnv`

```java
Environment getEnv()
```
