# ricemath-xprec-fft for Java

The jar holds the C library for each platform. You need no other install.
It needs Java 22 or later. Start Java with `--enable-native-access=ALL-UNNAMED`.

## Maven

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-xprec-fft</artifactId>
  <version>0.0.0</version>
</dependency>
```

## Gradle

```groovy
implementation 'com.ricemath:ricemath-xprec-fft:0.0.0'
```

## Platforms

The jar holds `native/<os>-<arch>/<file>` for:

- linux-x86_64, linux-aarch64
- macos-x86_64, macos-aarch64
- windows-x86_64, windows-aarch64

For another platform, the loader stops with an error that names the platform.
Then set the system property `ricemath.xprec-fft.lib` (or the environment variable
`RICEMATH_XPREC_FFT_LIB`) to the path of your own build of the C library.
