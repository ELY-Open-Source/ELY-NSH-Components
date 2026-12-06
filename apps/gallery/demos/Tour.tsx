import { signal, View } from "nsh";
import { Button, Tour } from "ely-nsh";

export default function TourDemo() {
  const open = signal(false);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Button label="Start tour" variant="primary" onPress={() => open.set(true)} />
      <Tour label="Start tour" open={open()} onClose={() => open.set(false)} steps={[
        { target: "Record", body: "Arm a track and press record to capture a take" },
        { target: "Mixer", body: "Balance each channel with its fader" },
        { target: "Export", body: "Bounce the mix or print stems when done" },
      ]} />
    </View>
  );
}
