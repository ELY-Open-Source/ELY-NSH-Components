import { signal, View } from "nsh";
import { ActionSheet, Button } from "ely-nsh";

export default function ActionSheetDemo() {
  const open = signal(false);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Button label="Take options" onPress={() => open.set(true)} />
      <ActionSheet open={open()} title="Take 3" actions={["Play", "Rename", "Duplicate", "Delete"]}
        onChoose={() => open.set(false)} onClose={() => open.set(false)} />
    </View>
  );
}
