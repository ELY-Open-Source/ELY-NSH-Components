import { View } from "nsh";
import { CreditScoreGauge } from "ely/banking";

/** 0555 CreditScoreGauge: a credit score on a gauge from 300 to 850, its band stamped under it and the score's recent months traced. */
export function Demo() {
  return (
    <View class="gap-6">
      <CreditScoreGauge score={752} history={[712, 718, 726, 731, 744, 752]} />
      <CreditScoreGauge score={641} history={[655, 650, 646, 641]} variant="meter" size="large" />
    </View>
  );
}
