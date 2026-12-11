import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2017 TagsInput: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2017" } });
  await measure(app, "2017 TagsInput mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2017 TAGSINPUT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
