import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0602 BundleOffer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0602" } });
  await measure(app, "0602 BundleOffer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0602 BUNDLEOFFER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
