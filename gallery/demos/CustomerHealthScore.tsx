import { View } from "nsh";
import { CustomerHealthScore } from "ely/saas";
import { sample } from "../samples/saas";

/** 1153 CustomerHealthScore: how healthy one customer account is: a score on a gauge, the factors behind it each on a lamp bar, and the score's path over recent weeks. */
export function Demo() {
  return (
    <View class="gap-6">
      <CustomerHealthScore account={sample.accounts[0]} score={82} factors={sample.health_factors} values={sample.health_values} trend={sample.health_trend} />
      <CustomerHealthScore account={sample.accounts[1]} score={34} factors={sample.health_factors} values={[0.2, 0.5, 0.1, 0.4]} trend={[61, 55, 48, 40, 34]} variant="meter" />
    </View>
  );
}
