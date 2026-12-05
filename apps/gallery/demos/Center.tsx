import { View } from "nsh";
import { Center, Text as Body } from "ely-nsh";

export default function CenterDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <View class="h-40">
        <Center>
          <Body text="120 BPM" />
        </Center>
      </View>
    </View>
  );
}
