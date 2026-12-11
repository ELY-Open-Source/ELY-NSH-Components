import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1163 CommitList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1163" } });
  await measure(app, "1163 CommitList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1163 COMMITLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
