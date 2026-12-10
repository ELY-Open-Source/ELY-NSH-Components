import { signal, View } from "nsh";
import { WarningPopup } from "ely/car";
import { Button } from "ely/ui";
import { sample } from "../samples/car";

/** 1631 WarningPopup: a vehicle warning that must be answered: what is wrong, what to do, and keys to acknowledge or be reminded later. */
export function Demo() {
  const open = signal(false);
  return (<View class="gap-4"><Button label={sample.warning_open} onPress={() => open.set(true)} /> <WarningPopup open={open()} title={sample.warning_title} body={sample.warning_body} variant="danger" onAcknowledge={() => open.set(false)} onLater={() => open.set(false)} /></View>);
}
