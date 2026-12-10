import { View } from "nsh";
import { ProductionSchedule } from "ely/industry";
import { sample } from "../samples/industry";

/** 2223 ProductionSchedule: the production plan: units planned per line per day as a grid with totals, a cell to open, and the week shown. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProductionSchedule lines={sample.lines} days={sample.days} quantities={[[480, 520, 500, 510, 460], [300, 320, 0, 340, 330], [620, 600, 640, 610, 580]]} week="W 14" />
      <ProductionSchedule lines={sample.lines} days={sample.days} quantities={[[460, 480, 470, 500, 420], [280, 300, 310, 0, 290], [600, 590, 610, 620, 560]]} week="W 15" variant="plain" />
    </View>
  );
}
