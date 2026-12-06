import { signal, View } from "nsh";
import { Button, Dialog, Text as Body } from "ely-nsh";

export default function DialogDemo() {
  const open = signal(false);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Button label="Bounce" onPress={() => open.set(true)} />
      <Dialog open={open()} title="Bounce session" onClose={() => open.set(false)}>
        <Body text="Bounce Night drive to a single stereo file." />
      </Dialog>
    </View>
  );
}
