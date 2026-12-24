import 'dart:ffi';

import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';

import 'proof.dart';

/// Runs the proof at startup and logs one line that CI looks for in logcat.
Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  String result;
  try {
    Future<Uint8List> bytes(String name) async =>
        Uint8List.sublistView(await rootBundle.load('assets/$name'));
    final timings = runProof(
      invoiceXml: await rootBundle.loadString('assets/invoice.xml'),
      csrProperties: await rootBundle.loadString('assets/csr.properties'),
      certificateDer: await bytes('certificate.der'),
      privateKeyDer: await bytes('private-key.der'),
    );
    result = 'FATOORA_PROOF PASS abi=${Abi.current()} $timings';
  } catch (error) {
    result = 'FATOORA_PROOF FAIL abi=${Abi.current()} $error';
  }
  // ignore: avoid_print
  print(result);
  runApp(Directionality(textDirection: TextDirection.ltr, child: Text(result)));
}
