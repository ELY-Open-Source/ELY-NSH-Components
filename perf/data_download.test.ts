import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1949 DataDownload: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1949" } });
  await measure(app, "1949 DataDownload mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1949 DATADOWNLOAD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
