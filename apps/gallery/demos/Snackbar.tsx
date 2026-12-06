import { signal, View } from "nsh";
import { Button, Snackbar } from "ely-nsh";

export default function SnackbarDemo() {
  const open = signal(false);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Button label="Remove take" onPress={() => open.set(true)} />
      <Snackbar message="Take 3 deleted" action="Undo" open={open()} onClose={() => open.set(false)} />
    </View>
  );
}
