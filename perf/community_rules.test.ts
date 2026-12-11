import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1911 CommunityRules: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1911" } });
  await measure(app, "1911 CommunityRules mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1911 COMMUNITYRULES");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
