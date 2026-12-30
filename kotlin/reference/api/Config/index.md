[All types](https://docs.fatoority.com/kotlin/reference/api/)

# Config

Source: https://docs.fatoority.com/kotlin/reference/api/Config/

Selects the ZATCA environment.

```kotlin
class Config : AutoCloseable
```

## Create

### `create`

```kotlin
fun create(env: Environment): Config
```

## Properties

| Property |
| --- |
| `env: Environment` |

## Methods

### `close`

```kotlin
fun close()
```

Release the native object. Safe to call twice.
