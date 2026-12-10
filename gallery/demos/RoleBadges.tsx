import { View } from "nsh";
import { RoleBadges } from "ely/social";
import { sample } from "../samples/social";

/** 1906 RoleBadges: the roles a member holds as tags, each removable by those allowed, with a key that adds one from the roles not yet held. */
export function Demo() {
  return (
    <View class="gap-6">
      <RoleBadges roles={sample.roles} options={sample.role_options} />
      <RoleBadges roles={sample.roles} options={sample.role_options} variant="ink" size="large" />
    </View>
  );
}
