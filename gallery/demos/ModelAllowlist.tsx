import { View } from "nsh";
import { ModelAllowlist } from "ely/ai";
import { sample } from "../samples/ai";

/** 2632 ModelAllowlist: which models may be used: how many are allowed of all, each model to allow with its provider, and a key to save. */
export function Demo() {
  return (
    <View class="gap-6">
      <ModelAllowlist models={sample.bench_models} providers={sample.bench_providers} allowed={sample.allowed_models} />
      <ModelAllowlist models={sample.bench_models} providers={sample.bench_providers} allowed={sample.allowed_models} variant="list" />
    </View>
  );
}
