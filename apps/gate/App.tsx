import { mount, Scroll, signal, Text, View } from "nsh";
import { Dialog, Fader, Knob, Oscilloscope } from "ely-nsh";
import { Market } from "./market";

const TAU = Math.PI * 2;
const sine = Array.from({ length: 64 }, (_, i) => Math.sin((i / 64) * TAU));
const harmonic = Array.from({ length: 128 }, (_, i) => {
  const t = (i / 128) * TAU;
  return Math.sin(t) + Math.sin(3 * t) / 3 + Math.sin(5 * t) / 5;
});

function Knobs() {
  const gain = signal(42);
  const stepped = signal(50);
  const cutoff = signal(64);
  return (
    <View class="flex-row flex-wrap items-end justify-center gap-6">
      <Knob label="GAIN" value={gain()} onChange={({ value }) => gain.set(value)} />
      <Knob label="STEP" value={stepped()} step={10} onChange={({ value }) => stepped.set(value)} />
      <Knob label="CUTOFF" size="large" max={127} value={cutoff()} onChange={({ value }) => cutoff.set(value)} />
    </View>
  );
}

function Faders() {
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

function Scopes() {
  return (
    <View class="flex-row flex-wrap items-start justify-center gap-6">
      <Oscilloscope label="SINE" samples={sine} />
      <Oscilloscope label="HARMONIC" samples={harmonic} rate={0.5} cycles={3} />
    </View>
  );
}

function Envelope() {
  const open = signal(false);
  const attack = signal(12);
  const release = signal(48);
  return (
    <View class="items-center">
      <View
        role="button"
        class="h-11 px-6 items-center justify-center rounded-sm border border-border active:bg-muted"
        onPress={() => open.set(true)}
      >
        <Text class="text-[10px] uppercase tracking-widest font-medium text-foreground">ENVELOPE</Text>
      </View>
      <Dialog open={open()} title="Envelope" onClose={() => open.set(false)}>
        <View class="flex-row justify-center gap-6">
          <Knob label="ATTACK" value={attack()} onChange={({ value }) => attack.set(value)} />
          <Knob label="RELEASE" value={release()} onChange={({ value }) => release.set(value)} />
        </View>
      </Dialog>
    </View>
  );
}

function App() {
  return (
    <Scroll testID="gate" class="flex-1 bg-background" contentStyle={{ alignItems: "center", gap: 36, padding: 36 }}>
      <Knobs />
      <Envelope />
      <Scopes />
      <Faders />
      <Market />
    </Scroll>
  );
}

mount(App);
