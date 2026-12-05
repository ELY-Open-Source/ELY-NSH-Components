import { View } from "nsh";
import { Card, Text as Body } from "ely-nsh";

export default function CardDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Card label="Bounce length">
        <Body text="3:42 min" />
      </Card>
    </View>
  );
}
