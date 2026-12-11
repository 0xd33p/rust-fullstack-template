# ADR 0003: Pin TypeScript 5.9

TypeScript 7 (the native build) no longer ships the JavaScript compiler API (`ts.factory`) that `openapi-typescript` (`typescript ^5.x`)
and `typescript-eslint` (`<6.1`) depend on. The whole workspace pins `typescript@~5.9`. Remove the pin once both tools support TypeScript 7.
