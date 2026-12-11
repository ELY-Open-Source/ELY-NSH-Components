import { View } from "nsh";
import { BudgetTransparency } from "ely/gov";
import { sample } from "../samples/gov";

/** 2522 BudgetTransparency: the city budget in the open: the year, spending by department as tiles, and each department's budget against what it spent. */
export function Demo() {
  return (
    <View class="gap-6">
      <BudgetTransparency years={["2024", "2025", "2026"]} year={2} departments={sample.departments} budget={[820, 1340, 610, 450, 980, 300]} spent={[790, 1290, 640, 410, 905, 260]} />
      <BudgetTransparency years={["2024", "2025", "2026"]} year={1} departments={sample.departments} budget={[820, 1340, 610, 450, 980, 300]} spent={[790, 1290, 640, 410, 905, 260]} variant="outline" />
    </View>
  );
}
