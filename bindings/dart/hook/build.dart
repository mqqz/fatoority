import 'dart:io';

import 'package:code_assets/code_assets.dart';
import 'package:hooks/hooks.dart';

/// Bundles the prebuilt native library for the platform being built.
void main(List<String> args) => build(args, (input, output) async {
  if (!input.config.buildCodeAssets) return;
  final code = input.config.code;
  final os = code.targetOS;
  final simulator =
      os == OS.iOS && code.iOS.targetSdk == IOSSdk.iPhoneSimulator;
  final target =
      '${os.name}_${simulator ? 'simulator_' : ''}${code.targetArchitecture.name}';
  final libraries = input.packageRoot.resolve('native/');
  final library = libraries.resolve(
    '$target/${os.dylibFileName('fatoora_ffi')}',
  );
  if (!File.fromUri(library).existsSync()) {
    // Fail here: an app built without the library would crash on first use.
    final directory = Directory.fromUri(libraries);
    final supported = [
      if (directory.existsSync())
        for (final entry in directory.listSync().whereType<Directory>())
          entry.uri.pathSegments.lastWhere((segment) => segment.isNotEmpty),
    ]..sort();
    final hint = os == OS.android
        ? ' Build for supported ABIs only, for example: '
              'flutter build apk --target-platform android-arm64,android-x64'
        : '';
    throw BuildError(
      message:
          'fatoority has no native library for $target. '
          'Available: ${supported.join(', ')}.$hint',
    );
  }
  output.dependencies.add(library);
  output.assets.code.add(
    CodeAsset(
      package: input.packageName,
      name: 'src/raw/lib.g.dart',
      linkMode: DynamicLoadingBundled(),
      file: library,
    ),
  );
});
