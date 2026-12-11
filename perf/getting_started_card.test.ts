import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1072 GettingStartedCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1072" } });
  await measure(app, "1072 GettingStartedCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1072 GETTINGSTARTEDCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
