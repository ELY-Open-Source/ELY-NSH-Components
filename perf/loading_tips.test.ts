import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2095 LoadingTips: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2095" } });
  await measure(app, "2095 LoadingTips mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2095 LOADINGTIPS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
