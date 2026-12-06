import { View } from "nsh";
import { HoverCard, Text as Body } from "ely-nsh";

export default function HoverCardDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <HoverCard trigger="Mara Linden">
        <Body text="Mix engineer on Night drive" />
      </HoverCard>
    </View>
  );
}
