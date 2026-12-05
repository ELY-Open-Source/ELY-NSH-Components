import { signal, View } from "nsh";
import { Button, Toast } from "ely-nsh";

export default function ToastDemo() {
  const open = signal(false);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Button label="Export stems" onPress={() => open.set(true)} />
      <Toast message="Stems exported" open={open()} onClose={() => open.set(false)} />
    </View>
  );
}
