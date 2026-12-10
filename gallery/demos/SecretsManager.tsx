import { View } from "nsh";
import { SecretsManager } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1192 SecretsManager: the secrets a pipeline can read: their names with when each changed, fields to add or replace one with a hidden value, and a confirm to delete the chosen one. */
export function Demo() {
  return (
    <View class="gap-6">
      <SecretsManager names={sample.secret_names} updated={sample.secret_updated} />
      <SecretsManager names={sample.secret_names} updated={sample.secret_updated} variant="index" />
    </View>
  );
}
