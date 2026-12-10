import { View } from "nsh";
import { DefrostButtons } from "ely/car";

/** 1676 DefrostButtons: keys to clear the glass: windscreen, rear window and mirrors, each latching with its lamp, and when they switch off. */
export function Demo() {
  return (
    <View class="gap-6">
      <DefrostButtons pressed={[0]} />
      <DefrostButtons pressed={[1, 2]} variant="ink" />
    </View>
  );
}
