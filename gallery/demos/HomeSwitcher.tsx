import { View } from "nsh";
import { HomeSwitcher } from "ely/home";
import { sample } from "../samples/home";

/** 1538 HomeSwitcher: the homes on one account, each with its address, to switch between, and a key to add a home. */
export function Demo() {
  return (
    <View class="gap-6">
      <HomeSwitcher homes={sample.homes} addresses={sample.home_addresses} current={0} />
      <HomeSwitcher homes={sample.homes} addresses={sample.home_addresses} current={1} variant="strip" />
    </View>
  );
}
