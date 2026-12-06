import { View } from "nsh";
import { Popover, Text as Body } from "ely-nsh";

export default function PopoverDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Popover trigger="Input source">
        <Body text="Choose the input this channel records from." />
      </Popover>
    </View>
  );
}
