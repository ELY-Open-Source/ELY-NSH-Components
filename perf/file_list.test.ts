import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0247 FileList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0247" } });
  await measure(app, "0247 FileList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0247 FILELIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
