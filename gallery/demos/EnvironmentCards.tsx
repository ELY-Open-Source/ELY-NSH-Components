import { View } from "nsh";
import { EnvironmentCards } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1188 EnvironmentCards: each environment as a card: the version it runs and when it changed, a health lamp, its response times as a trace, and a key to deploy to it. */
export function Demo() {
  return (
    <View class="gap-6">
      <EnvironmentCards names={sample.environments} versions={sample.env_versions} times={sample.env_times} health={sample.env_health} latency={sample.env_latency} />
      <EnvironmentCards names={sample.environments} versions={sample.env_versions} times={sample.env_times} health={sample.env_health} latency={sample.env_latency} variant="ink" />
    </View>
  );
}
