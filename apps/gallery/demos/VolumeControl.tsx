import { View, signal } from "nsh";
import { VolumeControl } from "ely-nsh";

export default function VolumeControlDemo() {
  const level = signal(0.7);
  return (
    <View class="w-full max-w-[320px] gap-9">
      <VolumeControl label="Monitor volume" value={level()} max={1}
        onChange={({ value }) => level.set(value)} />
    </View>
  );
}
