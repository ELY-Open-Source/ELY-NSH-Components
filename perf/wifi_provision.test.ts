import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1599 WifiProvision: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1599" } });
  await measure(app, "1599 WifiProvision mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1599 WIFIPROVISION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
