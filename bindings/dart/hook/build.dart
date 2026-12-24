import 'dart:io';

import 'package:code_assets/code_assets.dart';
import 'package:hooks/hooks.dart';

/// Bundles the prebuilt library staged by `scripts/build_dart.py`.
void main(List<String> args) => build(args, (input, output) async {
  if (!input.config.buildCodeAssets) return;
  final code = input.config.code;
  final os = code.targetOS;
  final target = '${os.name}_${code.targetArchitecture.name}';
  final library = input.packageRoot.resolve(
    'native/$target/${os.dylibFileName('fatoora_ffi')}',
  );
  if (!File.fromUri(library).existsSync()) {
    // Fail here: an app built without the library would crash on first use.
    final hint = os == OS.android
        ? ' Build for supported ABIs only, for example: '
              'flutter build apk --target-platform android-arm64,android-x64'
        : '';
    throw BuildError(
      message: 'fatoority has no native library for $target.$hint',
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
