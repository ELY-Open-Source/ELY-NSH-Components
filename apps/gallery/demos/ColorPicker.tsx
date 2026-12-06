import { signal } from "nsh";
import { ColorPicker } from "ely-nsh";

export default function ColorPickerDemo() {
  const color = signal("#3b6ea8");
  return <ColorPicker label="Track color" value={color()} onChange={({ value }) => color.set(value)} />;
}
