import { View } from "nsh";
import { ScrollArea, Text as Body } from "ely-nsh";

export default function ScrollAreaDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <View class="h-60">
        <ScrollArea label="Takes">
          {Array.from({ length: 12 }, (_, i) => `Take ${String(i + 1).padStart(2, "0")}`).map((take) => <Body text={take} />)}
        </ScrollArea>
      </View>
    </View>
  );
}
