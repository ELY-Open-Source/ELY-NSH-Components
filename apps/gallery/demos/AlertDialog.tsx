import { signal, View } from "nsh";
import { AlertDialog, Button, Text as Body } from "ely-nsh";

export default function AlertDialogDemo() {
  const open = signal(false);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Button label="Delete take" onPress={() => open.set(true)} />
      <AlertDialog open={open()} title="Delete take 3?" confirm="Delete"
        onClose={() => open.set(false)} onConfirm={() => open.set(false)}>
        <Body text="The take is removed from the session and cannot be restored." />
      </AlertDialog>
    </View>
  );
}
