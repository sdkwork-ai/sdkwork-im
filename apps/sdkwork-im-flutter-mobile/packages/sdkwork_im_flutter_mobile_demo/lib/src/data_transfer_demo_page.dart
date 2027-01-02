import 'package:flutter/material.dart';

import 'demo_registry.dart';

typedef ImFlutterDemoRunner = Future<Object?> Function(
  ImFlutterDemoFeature feature,
  String input,
);

class ImFlutterDataTransferDemoPage extends StatefulWidget {
  const ImFlutterDataTransferDemoPage({super.key, required this.runDemo});

  final ImFlutterDemoRunner runDemo;

  @override
  State<ImFlutterDataTransferDemoPage> createState() => _ImFlutterDataTransferDemoPageState();
}

class _ImFlutterDataTransferDemoPageState extends State<ImFlutterDataTransferDemoPage> {
  final TextEditingController _inputController = TextEditingController(text: 'player-2');
  String _output = 'Select a demo feature to run.';

  @override
  void dispose() {
    _inputController.dispose();
    super.dispose();
  }

  Future<void> _run(ImFlutterDemoFeature feature) async {
    setState(() => _output = 'Running ${feature.title}...');
    try {
      final result = await widget.runDemo(feature, _inputController.text.trim());
      if (!mounted) return;
      setState(() => _output = '${feature.title}\n$result');
    } catch (error) {
      if (!mounted) return;
      setState(() => _output = '${feature.title} failed\n$error');
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('IM Data Transfer Demo')),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: <Widget>[
          TextField(
            controller: _inputController,
            decoration: const InputDecoration(labelText: 'Peer principal / channel id'),
          ),
          const SizedBox(height: 12),
          for (final feature in imFlutterDemoFeatures)
            Card(
              child: ListTile(
                title: Text(feature.title),
                subtitle: Text(feature.description),
                trailing: FilledButton(
                  onPressed: () => _run(feature),
                  child: const Text('Run'),
                ),
              ),
            ),
          const SizedBox(height: 12),
          SelectableText(_output),
        ],
      ),
    );
  }
}
