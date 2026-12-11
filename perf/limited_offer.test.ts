import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2158 LimitedOffer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2158" } });
  await measure(app, "2158 LimitedOffer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2158 LIMITEDOFFER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
