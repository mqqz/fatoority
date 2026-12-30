---
title: "ZATCA E-Invoicing in Spring Boot{{ in_language }}"
description: Issue signed ZATCA Phase 2 invoices from a Spring Boot REST endpoint in {{ language }}, with one shared signer and a safe invoice chain.
---

# Spring Boot

Issue a signed invoice from a web request. Spring holds one signer, so the
certificate and key load once.

## Create the project

You need JDK 17 or later.

=== "Java"

    ```sh
    mkdir -p zatca-web/src/main/java/com/example/zatca && cd zatca-web
    curl -O https://docs.fatoority.com/assets/examples/sdk/java/spring-boot/pom.xml
    ```

    To add it to a Spring Boot project you already have:

    ```xml
    <dependency>
      <groupId>com.fatoority</groupId>
      <artifactId>fatoority</artifactId>
      <version>{{ version }}</version>
    </dependency>
    ```

=== "Kotlin"

    ```sh
    mkdir -p zatca-web/src/main/kotlin && cd zatca-web
    curl -O https://docs.fatoority.com/assets/examples/sdk/kotlin/spring-boot/build.gradle.kts
    curl -O https://docs.fatoority.com/assets/examples/sdk/kotlin/spring-boot/settings.gradle.kts
    ```

    To add it to a Spring Boot project you already have:

    ```kotlin
    implementation("com.fatoority:fatoority:{{ version }}")
    ```

Then download a practice certificate and key. They are public, so use them only for testing:

{{ files("certificate.pem", "private-key.pem") }}

## Add the service

=== "Java"

    Save this as `src/main/java/com/example/zatca/ZatcaApplication.java`
    ([download](/assets/examples/sdk/java/spring-boot/ZatcaApplication.java)):

    ```java
    --8<-- "docs/assets/examples/sdk/java/spring-boot/ZatcaApplication.java"
    ```

=== "Kotlin"

    Save this as `src/main/kotlin/ZatcaApplication.kt`
    ([download](/assets/examples/sdk/kotlin/spring-boot/ZatcaApplication.kt)):

    ```kotlin
    --8<-- "docs/assets/examples/sdk/kotlin/spring-boot/ZatcaApplication.kt"
    ```

Run it and create an invoice:

=== "Java"

    ```sh
    mvn spring-boot:run
    ```

=== "Kotlin"

    ```sh
    gradle bootRun
    ```

```sh
curl -X POST localhost:8080/invoices -H 'content-type: application/json' \
  -d '{"invoiceId": "INV-1", "lines": [{"description": "Notebook", "quantity": 2, "unitPrice": 50}]}'
```

The response has the hash, the QR code, the total of 115 and the signed XML. Wrong data gets
status 422 and a message that names the field.

## Before production

- Keep the counter and the last hash in your database, and lock the device's row
  while you issue an invoice, for example with `@Lock(PESSIMISTIC_WRITE)` in a
  `@Transactional` method. The example keeps them in memory, which works for one server only.
- Load the certificate and key from a secret store, not from the working folder.
- Send invoices to ZATCA from a scheduled job or a queue, so a slow network does not slow
  down the sale.
- Close every object you create. Only the signer lives as long as the application.

## Next

- [Report the invoice](api.md)
- [Show the QR code](qr.md)
- [Go live](go-live.md)
