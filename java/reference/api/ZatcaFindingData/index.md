[All types](https://docs.fatoority.com/java/reference/api/)

# ZatcaFindingData

Source: https://docs.fatoority.com/java/reference/api/ZatcaFindingData/

One validation finding with its source assertion, when applicable.

Plain data copied from `ZatcaFinding`, with nothing to close.

## Methods

### `getAssertionSite`

```java
String getAssertionSite()
```

Rule assertion that produced the finding, for business-rule findings.

### `getLayer`

```java
ValidationLayer getLayer()
```

The kind of check that produced the finding.

### `getCode`

```java
String getCode()
```

Library-owned rule identifier, independent of message wording.

### `getSeverity`

```java
Severity getSeverity()
```

Whether the finding makes the invoice invalid.

### `getMessage`

```java
String getMessage()
```

Human-readable text; the wording is not a stable API.

### `getLocationKind`

```java
ValidationLocationKind getLocationKind()
```

The kind of location, or null when the source cannot locate the finding.

### `getLocationPath`

```java
String getLocationPath()
```

The field path or XPath, or null for other location kinds.

### `getLocationLine`

```java
long getLocationLine()
```

One-based XML line, or null when the location is not XML coordinates.

### `getLocationColumn`

```java
long getLocationColumn()
```

One-based XML column, or null when unknown.
