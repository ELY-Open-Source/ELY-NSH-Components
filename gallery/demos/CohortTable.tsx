import { View } from "nsh";
import { CohortTable } from "ely/saas";
import { sample } from "../samples/saas";

/** 1079 CohortTable: retention by cohort: the share of each signup cohort still active period by period as shaded cells, measured by users or revenue, with the average after the first period. */
export function Demo() {
  return (
    <View class="gap-6">
      <CohortTable cohorts={sample.cohorts} periods={sample.cohort_periods} users={sample.cohort_users} revenue={sample.cohort_revenue} />
      <CohortTable cohorts={sample.cohorts} periods={sample.cohort_periods} users={sample.cohort_users} revenue={sample.cohort_revenue} variant="dots" />
    </View>
  );
}
