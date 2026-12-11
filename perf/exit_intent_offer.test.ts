import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0683 ExitIntentOffer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0683" } });
  await measure(app, "0683 ExitIntentOffer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0683 EXITINTENTOFFER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
