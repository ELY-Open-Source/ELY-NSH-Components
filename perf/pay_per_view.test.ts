import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2038 PayPerView: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2038" } });
  await measure(app, "2038 PayPerView mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2038 PAYPERVIEW");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
