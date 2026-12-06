import { host, type JSX, mount, signal, Text, View } from "nsh";
import {
  CurrencyInput, NumberField, PercentInput, RangeSlider, Rating, ScrubbableNumber, Slider, Stepper, UnitInput, VerticalSlider,
} from "ely-nsh";

// Test-only probes: each control writes what it holds as `<name>=<value>`; the launch parameter `only` mounts one component, so Tab lands on it first.
const only = host.params.only ?? null;

function Fixture() {
  const s = <T,>(name: string, start: T) => {
    const v = signal(start);
    return { v, read: () => `${name}=${JSON.stringify(v())}`, set: ({ value }: { value: T }) => v.set(value) };
  };
  const qty = s<number | null>("qty", 4), steps = s<number | null>("steps", 2), price = s<number | null>("price", 10);
  const mix = s<number | null>("mix", 50), freq = s<number | null>("freq", 440);
  const level = s<number | [number, number]>("level", 50), band = s<number | [number, number]>("band", [20, 80]);
  const gain = s<number | [number, number]>("gain", 50), stars = s("stars", 2), scrub = s("scrub", 60);
  const lanes = s<number | null>("lanes", null), span = s<number | [number, number] | null>("span", null);
  const tiny = s<number | null>("tiny", 0), asked = s<number | [number, number] | null>("asked", null);
  return (
    <View>
      {[
        ["NumberField", () => <NumberField label="Qty" value={qty.v()} min={0} max={10} onChange={qty.set} />],
        ["Stepper", () => <Stepper label="Steps" value={steps.v()} min={0} max={3} onChange={steps.set} />],
        ["CurrencyInput", () => <CurrencyInput label="Price" unit="$" step={0.5} value={price.v()} onChange={price.set} />],
        ["PercentInput", () => <PercentInput label="Mix" value={mix.v()} min={0} max={100} onChange={mix.set} />],
        ["UnitInput", () => <UnitInput label="Freq" unit="Hz" step={10} value={freq.v()} onChange={freq.set} />],
        ["Slider", () => <Slider label="Level" value={level.v()} onChange={level.set} />],
        ["RangeSlider", () => <RangeSlider label="Band" value={band.v()} step={10} onChange={band.set} />],
        ["VerticalSlider", () => <VerticalSlider label="Gain" value={gain.v()} onChange={gain.set} />],
        ["StepperEmpty", () => <Stepper label="Lanes" value={lanes.v()} min={1} max={8} onChange={lanes.set} />],
        ["RangeSliderBare", () => <RangeSlider label="Span" onChange={span.set} />],
        ["StepperTiny", () => <Stepper label="Tiny" value={tiny.v()} min={0} max={1} step={0.0000001} onChange={tiny.set} />],
        ["SliderRejecting", () => <Slider label="Held" value={50} onChange={asked.set} />],
        ["SliderDisabled", () => <Slider label="Locked" value={50} disabled onChange={asked.set} />],
        ["Rating", () => <Rating label="Stars" value={stars.v()} onChange={stars.set} />],
        ["ScrubbableNumber", () => <ScrubbableNumber label="Scrub" value={scrub.v()} step={10} onChange={scrub.set} />],
      ]
        .filter(([n]) => only === null || only === n)
        .map(([, make]) => (make as () => JSX.Element)())}
      {[qty, steps, price, mix, freq, level, band, gain, stars, scrub, lanes, span, tiny, asked].map((p) => <Text>{p.read()}</Text>)}
    </View>
  );
}

mount(Fixture);
