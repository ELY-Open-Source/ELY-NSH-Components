import { View } from "nsh";
import { Divider, Text as Body } from "ely-nsh";

export default function DividerDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <View>
        <Body text="Inputs" />
        <Divider />
        <Body text="Outputs" />
      </View>
    </View>
  );
}
