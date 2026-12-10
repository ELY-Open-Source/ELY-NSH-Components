import { View } from "nsh";
import { StorefrontThemeEditor } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0698 StorefrontThemeEditor: dressing the storefront: the accent colour, the type and the layout picked on one side, a sample card taking them on the other, published with a key. */
export function Demo() {
  return (
    <View class="gap-6">
      <StorefrontThemeEditor color="#ff5a1f" fonts={sample.fonts} />
      <StorefrontThemeEditor color="#2b6cff" fonts={sample.fonts} variant="compact" />
    </View>
  );
}
