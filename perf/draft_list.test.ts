import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2020 DraftList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2020" } });
  await measure(app, "2020 DraftList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2020 DRAFTLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
