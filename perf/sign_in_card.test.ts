import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1045 SignInCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1045" } });
  await measure(app, "1045 SignInCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1045 SIGNINCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
