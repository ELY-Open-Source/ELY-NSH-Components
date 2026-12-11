import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0637 GiftOptions: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0637" } });
  await measure(app, "0637 GiftOptions mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0637 GIFTOPTIONS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
