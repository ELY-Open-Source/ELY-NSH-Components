import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1309 HeadroomIndicator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1309" } });
  await measure(app, "1309 HeadroomIndicator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1309 HEADROOMINDICATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
