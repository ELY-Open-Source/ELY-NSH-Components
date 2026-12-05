import { signal, View } from "nsh";
import { TransferList } from "ely-nsh";

export default function TransferListDemo() {
  const v = signal(["Kick", "Bass"]);
  return (
    <View class="w-full max-w-[480px] gap-9">
      <TransferList label="Channels" options={["Kick", "Snare", "Hats", "Bass", "Lead", "Vocal"]} value={v()} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
