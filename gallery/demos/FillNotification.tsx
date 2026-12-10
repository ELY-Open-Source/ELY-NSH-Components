import { signal, View } from "nsh";
import { FillNotification } from "ely/finance";
import { Button } from "ely/ui";
import { sample } from "../samples/finance";

/** 0388 FillNotification: a fill announced as a toast with its price and size, the order one press away. */
export function Demo() {
  const open = signal(false);
  return (
    <View class="gap-4">
      <Button label={sample.simulate_fill} onPress={() => open.set(true)} />
      <FillNotification open={open()} fill={sample.fill} onClose={() => open.set(false)} onView={() => open.set(false)} />
    </View>
  );
}
