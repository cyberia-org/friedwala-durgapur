const FALLBACK = [
  {id:1,name:"Fried Chicken Bucket (6 pcs)",category:"Fried",price:399,veg:false},
  {id:2,name:"Crispy Chicken Strips",category:"Fried",price:179,veg:false},
  {id:3,name:"Chicken Popcorn",category:"Fried",price:149,veg:false},
  {id:4,name:"Crispy Veg Burger",category:"Burgers",price:99,veg:true},
  {id:5,name:"Zinger Chicken Burger",category:"Burgers",price:139,veg:false},
  {id:6,name:"Peri Peri Fries",category:"Sides",price:89,veg:true},
  {id:7,name:"Cheese Fingers",category:"Sides",price:119,veg:true},
  {id:8,name:"Cold Drink",category:"Drinks",price:40,veg:true}];
let wasm = null;
try { wasm = await import("./pkg/friedwala_wasm.js"); await wasm.default(); } catch (e) { console.info("WASM unavailable, using fallback", e.message); wasm = null; }
const menu = c => wasm ? JSON.parse(wasm.menu_json(c)) : FALLBACK.filter(i => c === "All" || i.category === c);
const total = ids => wasm ? wasm.order_total(ids.join(",")) : ids.reduce((s, id) => s + (FALLBACK.find(i => i.id === id)?.price ?? 0), 0);
const cats = ["All","Fried","Burgers","Sides","Drinks"];
let cur = "All", picks = [];
const tabs = document.getElementById("tabs"), list = document.getElementById("items"), tot = document.getElementById("total");
function render(){
  tabs.replaceChildren(...cats.map(c => { const b = document.createElement("button"); b.textContent = c; b.setAttribute("role","tab"); b.setAttribute("aria-selected", c === cur); b.onclick = () => { cur = c; render(); }; return b; }));
  list.replaceChildren(...menu(cur).map(i => { const li = document.createElement("li");
    const s = document.createElement("span"); s.innerHTML = `<span class="${i.veg?"veg":"nonveg"}">●</span> `; s.append(`${i.name} – ₹${i.price}`);
    const b = document.createElement("button"); b.textContent = "Add"; b.onclick = () => { picks.push(i.id); upd(); };
    li.append(s, b); return li; }));
  upd();
}
function upd(){ tot.textContent = "₹" + total(picks); }
document.getElementById("clear").onclick = () => { picks = []; upd(); };
render();
