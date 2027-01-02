import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:sdkwork_im_flutter_mobile_demo/sdkwork_im_flutter_mobile_demo.dart';

import '../bootstrap/sdk_clients.dart';

/// Host-owned wrapper binding the independent demo package page to the
/// application's injected IM SDK composition. The label is shown only when
/// the materialized environment is not production.
class ImFlutterDemoHome extends StatefulWidget {
  const ImFlutterDemoHome({super.key});

  @override
  State<ImFlutterDemoHome> createState() => _ImFlutterDemoHomeState();
}

class _ImFlutterDemoHomeState extends State<ImFlutterDemoHome> {
  late final ImFlutterDataTransferDemoService _service;

  @override
  void initState() {
    super.initState();
    _service = ImFlutterDataTransferDemoService(
      resolveClient: () => getSdkClients().im,
    );
  }

  @override
  void dispose() {
    _service.disconnect();
    super.dispose();
  }

  Future<String> _runDemo(ImFlutterDemoFeature feature, String input) async {
    final trimmed = input.trim();
    final channelId = trimmed.startsWith('dch_') ? trimmed : null;
    final peer = channelId == null && trimmed.isNotEmpty ? trimmed : 'player-2';
    final result = await _service.runFeature(
      feature.id,
      peer: peer,
      channelId: channelId,
    );
    return const JsonEncoder.withIndent('  ').convert(result);
  }

  @override
  Widget build(BuildContext context) {
    return ImFlutterDataTransferDemoPage(runDemo: _runDemo);
  }
}
