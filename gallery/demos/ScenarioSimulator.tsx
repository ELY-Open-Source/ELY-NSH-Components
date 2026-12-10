import { View } from "nsh";
import { ScenarioSimulator } from "ely/finance";
import { sample } from "../samples/finance";

/** 0454 ScenarioSimulator: shocks to equities, rates and currencies on sliders, the portfolio's P&L recomputed as they move and split by asset class. */
export function Demo() {
  return (
    <View class="gap-6">
      <ScenarioSimulator classes={sample.classes} sensitivities={[[2400, -10, 300], [0, -820, 0], [600, -40, 900], [180, 0, 150], [0, 0, 0]]} />
      <ScenarioSimulator classes={sample.classes} sensitivities={[[2400, -10, 300], [0, -820, 0], [600, -40, 900]]} variant="ink" />
    </View>
  );
}
