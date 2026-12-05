import { signal, View } from "nsh";
import { Fader } from "ely-nsh";

export default function Faders() {
  const send = signal(30);
  const level = signal(-12);
  const master = signal(100);
  return (
    <View class="flex-row flex-wrap items-end justify-center gap-6">
      <Fader label="SEND" value={send()} onChange={({ value }) => send.set(value)} />
      <Fader label="LEVEL" min={-60} max={12} value={level()} onChange={({ value }) => level.set(value)} />
      <Fader label="MASTER" size="large" max={127} value={master()} onChange={({ value }) => master.set(value)} />
    </View>
  );
}
