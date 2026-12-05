import { View } from "nsh";
import { Button, Tooltip } from "ely-nsh";

export default function TooltipDemo() {
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Tooltip text="Solo channel (S)">
        <Button label="Solo" />
      </Tooltip>
    </View>
  );
}
