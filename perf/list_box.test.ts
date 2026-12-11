import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0035 ListBox: moves the choice", async () => {
  const app = await open("../App.tsx", { storage: { page: "0035" } });
  await app.press("0035 LISTBOX");
  await measure(app, "0035 ListBox choose", async () => {
    for (let i = 0; i < 4; i++) {
      await app.press("label:03 TAPE PAD >> nth=0");
      await app.press("label:06 LAB DRONE >> nth=0");
      await app.wait(100);
    }
  });
}, 60_000);
