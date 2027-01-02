import 'package:flutter_test/flutter_test.dart';
import 'package:sdkwork_im_flutter_mobile_demo/sdkwork_im_flutter_mobile_demo.dart';

void main() {
  test('registers one feature demo per data-transfer capability', () {
    expect(imFlutterDemoFeatures.length, 8);
    final ids = imFlutterDemoFeatures.map((feature) => feature.id).toSet();
    expect(ids.length, imFlutterDemoFeatures.length);
    for (final feature in imFlutterDemoFeatures) {
      expect(feature.routeId.startsWith('$imFlutterDemoRouteNamespace.'), isTrue);
      expect(feature.sdkOperations, isNotEmpty);
      expect(feature.steps, isNotEmpty);
      expect(feature.entry, 'lib/sdkwork_im_flutter_mobile_demo.dart');
    }
  });
}
