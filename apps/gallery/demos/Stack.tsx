import { View } from "nsh";
import { Stack, Text as Body } from "ely-nsh";

export default function StackDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Stack>
        <Body text="Night drive" />
        <Body text="Low tide" />
        <Body text="Static" />
      </Stack>
    </View>
  );
}
