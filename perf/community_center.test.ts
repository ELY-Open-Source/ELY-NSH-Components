import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2515 CommunityCenter: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2515" } });
  await measure(app, "2515 CommunityCenter mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2515 COMMUNITYCENTER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
