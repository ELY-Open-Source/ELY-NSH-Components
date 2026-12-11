import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1139 FeatureFlags: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1139" } });
  await measure(app, "1139 FeatureFlags mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1139 FEATUREFLAGS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
