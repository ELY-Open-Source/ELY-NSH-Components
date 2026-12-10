import { signal, View } from "nsh";
import { AppDrawer } from "ely/car";
import { Button } from "ely/ui";
import { sample } from "../samples/car";

/** 1671 AppDrawer: every app on the car in a drawer: a search that filters them, and the apps in order. */
export function Demo() {
  const open = signal(false);
  return (<View class="gap-4"><Button label={sample.drawer_open} onPress={() => open.set(true)} /> <AppDrawer open={open()} apps={sample.apps} onClose={() => open.set(false)} /></View>);
}
