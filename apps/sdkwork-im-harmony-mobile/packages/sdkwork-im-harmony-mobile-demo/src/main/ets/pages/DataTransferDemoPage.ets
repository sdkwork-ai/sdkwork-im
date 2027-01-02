import {
  IM_HARMONY_DEMO_FEATURES,
  type ImHarmonyDemoFeature,
} from '../Index';

@Component
export struct ImHarmonyDataTransferDemoPage {
  @State output: string = 'Select a data-transfer demo feature to run.';
  @State peer: string = 'player-2';
  onRunFeature: (feature: ImHarmonyDemoFeature, peer: string) => Promise<string> = async () => 'Demo runner is not bound.';

  private async runFeature(feature: ImHarmonyDemoFeature): Promise<void> {
    this.output = 'Running ' + feature.title + '...';
    try {
      this.output = await this.onRunFeature(feature, this.peer);
    } catch (error) {
      this.output = feature.title + ' failed: ' + String(error);
    }
  }

  build() {
    Column({ space: 12 }) {
      Text('IM Data Transfer Demo')
        .fontSize(20)
        .fontWeight(FontWeight.Bold)
      TextInput({ text: this.peer, placeholder: 'Peer principal / channel id' })
        .onChange((value: string) => {
          this.peer = value;
        })
      List({ space: 10 }) {
        ForEach(IM_HARMONY_DEMO_FEATURES, (feature: ImHarmonyDemoFeature) => {
          ListItem() {
            Column({ space: 4 }) {
              Text(feature.title)
                .fontSize(16)
                .fontWeight(FontWeight.Medium)
              Text(feature.description)
                .fontSize(12)
              Text(feature.routeId)
                .fontSize(10)
              Button('Run')
                .onClick(() => {
                  this.runFeature(feature);
                })
            }
          }
        })
      }
      Text(this.output)
        .fontSize(12)
    }
    .padding(16)
  }
}
