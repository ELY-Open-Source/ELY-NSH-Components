import { View } from "nsh";
import { PlanComparison } from "ely/saas";
import { sample } from "../samples/saas";

/** 1103 PlanComparison: every feature of every plan: features grouped under their areas in an outline table, a cell per plan, with views that narrow it to one area. */
export function Demo() {
  return (
    <View class="gap-6">
      <PlanComparison plans={sample.plans} areas={sample.plan_areas} features={sample.plan_features} members={sample.feature_areas} values={sample.plan_values} />
      <PlanComparison plans={sample.plans} areas={sample.plan_areas} features={sample.plan_features} members={sample.feature_areas} values={sample.plan_values} variant="outline" />
    </View>
  );
}
