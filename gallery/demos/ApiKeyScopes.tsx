import { View } from "nsh";
import { ApiKeyScopes } from "ely/ai";
import { sample } from "../samples/ai";

/** 2631 ApiKeyScopes: one API key: the key masked with a key to copy it, the scopes it may use, the day it expires, and a key to revoke it that asks first. */
export function Demo() {
  return (
    <View class="gap-6">
      <ApiKeyScopes key={sample.api_key} scopes={sample.api_scopes} granted={sample.api_granted} expires="2027-03-01" />
      <ApiKeyScopes key={sample.api_key} scopes={sample.api_scopes} granted={sample.api_granted} expires="2027-06-30" variant="accent" />
    </View>
  );
}
