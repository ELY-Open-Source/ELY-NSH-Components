import { signal } from "nsh";
import { CurveEditor } from "ely-nsh";

export default function CurveEditorDemo() {
  const curve = signal([{ x: 0, y: 1 }, { x: 0.4, y: 0.8 }, { x: 0.8, y: 0.25 }, { x: 1, y: 0 }]);
  return <CurveEditor label="Fade curve" value={curve()} onChange={({ value }) => curve.set(value)} />;
}
