import { View } from "nsh";
import { LoadBalancerConfig } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1245 LoadBalancerConfig: a load balancer's setup: the balancing method as cards, the backend targets as slots to add, move and remove, the health check path and interval, and a save key. */
export function Demo() {
  return (
    <View class="gap-6">
      <LoadBalancerConfig targets={sample.lb_targets} path={sample.health_path} interval={15} />
      <LoadBalancerConfig targets={sample.lb_targets} method={2} path={sample.health_path} interval={30} loading={true} variant="bare" />
    </View>
  );
}
