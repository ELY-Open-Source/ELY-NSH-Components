import { View } from "nsh";
import { IntegrationsGallery } from "ely/saas";
import { sample } from "../samples/saas";

/** 1125 IntegrationsGallery: the apps a workspace can connect: a search, tabs by category with counts, and a grid of app cards marked connected or not. */
export function Demo() {
  return (
    <View class="gap-6">
      <IntegrationsGallery names={sample.apps} categories={sample.app_categories} members={sample.app_members} connected={[0, 3]} />
      <IntegrationsGallery names={sample.apps} categories={sample.app_categories} members={sample.app_members} connected={[1]} variant="masonry" />
    </View>
  );
}
