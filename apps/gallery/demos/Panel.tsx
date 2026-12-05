import { View } from "nsh";
import { Panel, Text as Body } from "ely-nsh";

export default function PanelDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Panel label="Master">
        <Body text="Limiter on, ceiling at -1 dB." />
      </Panel>
    </View>
  );
}
