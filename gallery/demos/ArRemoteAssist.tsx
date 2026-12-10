import { View } from "nsh";
import { ArRemoteAssist } from "ely/industry";

/** 2222 ArRemoteAssist: remote help through augmented reality: the field camera live, tools to mark up what it shows, and the call keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <ArRemoteAssist src="asset:/gallery/assets/scope.mp4" expert="Lena Vogt" />
      <ArRemoteAssist src="asset:/gallery/assets/scope.mp4" expert="Omar Haddad" variant="bare" />
    </View>
  );
}
