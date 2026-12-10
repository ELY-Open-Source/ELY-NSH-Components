import { View } from "nsh";
import { ApiKeyManager } from "ely/saas";
import { sample } from "../samples/saas";

/** 1097 ApiKeyManager: API keys: a table of each key's name, prefix, scopes and last use, and a row to make another with its scopes, shown once in full with a warning to copy it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ApiKeyManager names={sample.api_keys} prefixes={sample.key_prefixes} scopes={sample.key_scopes} used={sample.activity_times} fresh="" />
      <ApiKeyManager names={sample.api_keys} prefixes={sample.key_prefixes} scopes={sample.key_scopes} used={sample.activity_times} fresh={sample.token} variant="striped" />
    </View>
  );
}
