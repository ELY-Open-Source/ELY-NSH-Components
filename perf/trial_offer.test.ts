import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2048 TrialOffer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2048" } });
  await measure(app, "2048 TrialOffer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2048 TRIALOFFER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
