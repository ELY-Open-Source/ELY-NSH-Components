import { View } from "nsh";
import { TenantSwitcher } from "ely/saas";
import { sample } from "../samples/saas";

/** 1157 TenantSwitcher: moving between the organizations a user belongs to: the current one's mark, name and role, a pane of the others with a search, and a key to create a new one. */
export function Demo() {
  return (
    <View class="gap-6">
      <TenantSwitcher tenants={sample.accounts} roles={sample.tenant_roles} current={0} />
      <TenantSwitcher tenants={sample.accounts} roles={sample.tenant_roles} current={2} variant="ink" />
    </View>
  );
}
