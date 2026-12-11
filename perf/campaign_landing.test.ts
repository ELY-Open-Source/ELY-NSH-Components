import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0678 CampaignLanding: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0678" } });
  await measure(app, "0678 CampaignLanding mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0678 CAMPAIGNLANDING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
