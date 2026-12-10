import { signal, View } from "nsh";
import { NormalizeDialog } from "ely/audio";
import { Button } from "ely/ui";
import { sample } from "../samples/audio";

/** 1342 NormalizeDialog: a dialog to bring a clip to a set level: peak or loudness, the target level, the gain it will apply, and apply and cancel keys. */
export function Demo() {
  const open = signal(false);
  return (
    <View class="gap-4">
      <Button label={sample.normalize_open} onPress={() => open.set(true)} />
      <NormalizeDialog open={open()} peak={-7.4} target={-1} onApply={() => open.set(false)} onCancel={() => open.set(false)} />
    </View>
  );
}
