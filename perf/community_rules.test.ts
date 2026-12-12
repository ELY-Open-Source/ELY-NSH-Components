import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1911 CommunityRules: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1911" } });
  await measure(app, "1911 CommunityRules theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
