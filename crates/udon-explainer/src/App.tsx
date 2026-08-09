import { invoke } from "@tauri-apps/api/core";
import "./App.css";
import { listen } from "@tauri-apps/api/event";
import { createSignal, For, Show } from "solid-js";

let App = () => {
  let [ pc, setPc ] = createSignal(0);

  let bytecodeContainer!: HTMLDivElement;
  let heapContainer!: HTMLDivElement;
  let stackContainer!: HTMLDivElement;
  let explainContainer!: HTMLDivElement;

  let opcode: any = {
    0: "Nop",
    1: "Push",
    2: "Pop",
    4: "JumpIfFalse",
    5: "Jump",
    6: "Extern",
    7: "Annotation",
    8: "JumpIndirect",
    9: "Copy",
  };

  let bytecode: number[] = [];
  let stack: number[] = [];
  let heap: any[] = [];

  let instrMap: any = {};
  let instrToHeapAddrMap: any = {};
  let heapMap: any = {};

  let scrollSnap = true;

  let formatArray = ( array: any ): string => {
    let text = [];

    for(let el of array){
      text.push(el[1].c);
    }

    return text.join(", ");
  }

  let explainOpCode = async () => {
    let op = opcode[bytecode[pc()]];

    explainContainer.innerHTML = "";
    explainContainer.appendChild(<div class="px-2 bg-gray-400 rounded-[5px] inline-block">{op}</div> as Node);
    explainContainer.appendChild(<br /> as Node);
    explainContainer.appendChild(<br /> as Node);

    switch(op){
    case "Nop":
      explainContainer.appendChild(<div>The instruction doesn't do anything.</div> as Node);
      break;
    case "Push":
      let heap_addr1 = bytecode[pc() + 1];
      explainContainer.appendChild(<div>Pushes the value <span class="px-2 bg-gray-400 rounded-[5px] inline-block">{heap_addr1}</span> onto the stack.</div> as Node);
      explainContainer.appendChild(<div>
        <br />Referencing heap value:<br />
        <div class="p-2 inline-flex select-none">
          <div class="mr-2 px-2 bg-black text-white">0x{heap_addr1.toString(16)}</div>
          <span class="px-2 bg-gray-400 rounded-[5px] inline-block">{heap[heap_addr1].t}</span> 
          &nbsp;{heap[heap_addr1].c}
        </div>
      </div> as Node);
      
      break;
    case "Pop":
      explainContainer.appendChild(<div>Pops the next value off the stack <span class="px-2 bg-gray-400 rounded-[5px] inline-block">{stack[0]}</span> and sets it as the result value.</div> as Node);
      break;
    case "Copy":
      explainContainer.appendChild(<div>Copies the value from heap address <span class="px-2 bg-gray-400 rounded-[5px] inline-block">{stack[0]}</span> to <span class="px-2 bg-gray-400 rounded-[5px] inline-block">{stack[1]}</span>.</div> as Node);
      break;
    case "Jump":
      let jump_to_op_index = bytecode[pc() + 1] / 4;
      let jump_to_op = opcode[bytecode[jump_to_op_index]];

      explainContainer.appendChild(<div>Jumps to:</div> as Node);
      explainContainer.appendChild(<div class="p-2 hover:bg-gray-400 flex w-[15vw] select-none executing-next" onClick={() => { if(scrollSnap)instrMap[jump_to_op_index].scrollIntoView() }}>
        <div>{ jump_to_op }</div>
        <Show when={jump_to_op !== "Nop" && jump_to_op !== "Pop" && jump_to_op !== "Copy"}>
          <div class="ml-2 px-2 bg-gray-300 rounded-[5px]">0x{ bytecode[jump_to_op_index + 1].toString(16) }</div>
        </Show>
      </div> as Node);
      break;
    case "Extern":
      let heap_addr = bytecode[pc() + 1];
      let externName = heap[heap_addr].c;
      
      let arg_num: number = await invoke('get_extern_arg_length', { externName })
      let args = [];

      for (let i = 0; i < arg_num; i++)args.push(heap[stack[stack.length - 1 - i]]);

      let returnAddr = null;
      if(!externName.endsWith("Void"))returnAddr = stack[stack.length - arg_num];
      
      console.log(returnAddr, arg_num, stack)

      explainContainer.appendChild(<div>Calls the external C# function <span class="px-2 bg-gray-400 rounded-[5px] inline-block">{externName}</span></div> as Node);
      explainContainer.appendChild(<div>
        With arguments
        <For each={args}>
          { item => <span class="px-2 bg-gray-400 rounded-[5px] inline-block mx-1">{ item.t === "Array" ? JSON.stringify(item.c.map((x: any) => x[1].c)) : item.c }</span>}
        </For>
      </div> as Node);
      explainContainer.appendChild(<div>Returns to <span class="px-2 bg-gray-400 rounded-[5px] inline-block">0x{ returnAddr!.toString(16) }</span></div> as Node);
      break;
    case "JumpIfFalse":
      let jump_to_op_index1 = bytecode[pc() + 1] / 4;
      let jump_to_op1 = opcode[bytecode[jump_to_op_index1]];

      let cond_value = stack[0];

      explainContainer.appendChild(<div>{ heap[cond_value].c === false ? "Will Jump.": "Will Not Jump." }</div> as Node);
      explainContainer.appendChild(<br /> as Node);

      explainContainer.appendChild(<div>If <span class="px-2 bg-gray-400 rounded-[5px] inline-block">0x{cond_value.toString(16)}</span> is false jump to:</div> as Node);
      explainContainer.appendChild(<div class="p-2 hover:bg-gray-400 flex w-[15vw] select-none executing-next" onClick={() => { if(scrollSnap)instrMap[jump_to_op_index1].scrollIntoView() }}>
        <div>{ jump_to_op1 }</div>
        <Show when={jump_to_op1 !== "Nop" && jump_to_op1 !== "Pop" && jump_to_op1 !== "Copy"}>
          <div class="ml-2 px-2 bg-gray-300 rounded-[5px]">0x{ bytecode[jump_to_op_index1 + 1].toString(16) }</div>
        </Show>
      </div> as Node);
      break;
    }
  }

  listen<number>('program-counter-update', ( ev ) => {
    for(let h of Object.values(instrMap)){
      // @ts-ignore
      h.classList.remove("executing");
      // @ts-ignore
      h.classList.remove("executing-next");
    }

    for(let h of Object.values(heapMap)){
      // @ts-ignore
      h.classList.remove("executing");
    }

    setPc(ev.payload);
    explainOpCode();

    let div = instrMap[ev.payload];
    div.classList.add("executing");
    if(scrollSnap)div.scrollIntoView();

    let div1 = heapMap[instrToHeapAddrMap[ev.payload]];
    if(div1){
      div1.classList.add("executing");
      if(scrollSnap)div1.scrollIntoView();
    }

    if(bytecode[pc()] === 9){
      // If it's a copy instruction
      heapMap[stack[0]].classList.add("executing");
      heapMap[stack[1]].classList.add("executing");
      if(scrollSnap)heapMap[stack[0]].scrollIntoView();
    }

    if(bytecode[pc()] === 5){
      // If it's a jump instruction
      instrMap[bytecode[pc() + 1] / 4].classList.add("executing-next");
    }

    if(bytecode[pc()] === 4){
      // If it's a jumpiffalse instruction
      instrMap[bytecode[pc() + 1] / 4].classList.add("executing-next");

      heapMap[stack[0]].classList.add("executing");
      if(scrollSnap)heapMap[stack[0]].scrollIntoView();
    }
  });

  listen<any[]>('heap-update', ( ev ) => {
    let heapValues: any[] = Object.values(heapMap);
    heap = ev.payload;

    for (let i = 0; i < heapValues.length; i++) {
      let newValue = ev.payload[i];

      heapValues[i].innerHTML = `
        <div class="mr-2 px-2 bg-black text-white">0x${i.toString(16)}</div>
        <div class="mr-2 px-2 bg-gray-300 rounded-[5px]">${ newValue.t }</div>
        <div>${ newValue.c !== undefined ? ( newValue.t === "Array" ? formatArray(newValue.c) : newValue.c ) : "" }</div>`;
    }
  })

  listen<number[]>('stack-update', ( ev ) => {
    stackContainer.innerHTML = "";

    stack = ev.payload;
    ev.payload.forEach(val => {
      stackContainer.appendChild(<div class="m-2">{ val }</div> as Node)
    })
  })

  listen<[ number[], any[] ]>('program-compiled', ( ev ) => {
    console.log(ev.payload);

    bytecode = ev.payload[0];
    heap = ev.payload[1];

    let firstHeapValueUsed = null;

    bytecodeContainer.innerHTML = "";
    for (let i = 0; i < bytecode.length; i++) {
      let code = opcode[bytecode[i]];

      let heapValue: null | number = null;
      let jumpValue: null | number = null;
      let jumpWaitFadeout = false;

      let div = <div 
        class={ "p-2 hover:bg-gray-400 flex select-none" + ( i === 0 ? " executing": "" ) }
        onMouseEnter={() => {
          if(heapValue !== null){
            heapMap[heapValue].classList.add("selected");
          } else if(jumpValue !== null){
            instrMap[jumpValue].classList.add("selected");
          }
        }}
        onClick={() => {
          if(heapValue !== null){
            if(scrollSnap)heapMap[heapValue].scrollIntoView();
          } else if(jumpValue !== null){
            jumpWaitFadeout = true;
            console.log(jumpValue);
            if(scrollSnap)instrMap[jumpValue].scrollIntoView();
          }
        }}
        onMouseLeave={() => {
          if(heapValue !== null){
            heapMap[heapValue].classList.remove("selected");
          } else if(jumpValue !== null){
            setTimeout(() => {
              instrMap[jumpValue!].classList.remove("selected");
            }, jumpWaitFadeout ? 1000 : 0);
          }
        }}
      >
        <div>{ code }</div>
      </div> as HTMLDivElement;

      instrMap[i] = div;

      if(code !== "Nop" && code !== "Pop" && code !== "Copy"){
        i += 1;

        if(code !== "Jump" && code !== "JumpIfFalse"){
          heapValue = bytecode[i];
          if(i === 1)firstHeapValueUsed = heapValue;
        } else
          jumpValue = bytecode[i] / 4;

        instrToHeapAddrMap[i - 1] = bytecode[i];

        div.appendChild(<div class="ml-2 px-2 bg-gray-300 rounded-[5px]">0x{ bytecode[i].toString(16) }</div> as Node);
      }

      bytecodeContainer.appendChild(div as Node);
    }

    heapContainer.innerHTML = "";
    console.log(heap);

    heap.forEach((val, indx) => {
      let div = <div class={"p-2 hover:bg-gray-400 flex select-none" + ( indx === firstHeapValueUsed ? " executing": "" )}>
        <div class="mr-2 px-2 bg-black text-white">0x{ indx.toString(16) }</div>
        <div class="mr-2 px-2 bg-gray-300 rounded-[5px]">{ val.t }</div> 
        <div>{ val.c }</div>
      </div>;

      heapMap[indx] = div;
      heapContainer.appendChild(div as Node);
    })

    explainOpCode();
  });

  let autoStep = () => {
    // scrollSnap = false;
    setInterval(() => {
      invoke('step');
    }, 100);
  }

  return (
    <>
      <div class="h-[10vh]">
        <div 
          class="px-10 py-2 bg-gray-500 inline-block rounded-[10px] select-none" 
          onClick={() => invoke('compile')}
        >
          Compile test.cpp
        </div>

        <div 
          class="ml-2 px-10 py-2 bg-gray-500 inline-block rounded-[10px] select-none" 
          onClick={() => invoke('step')}
        >
          Step
        </div>

        <div 
          class="ml-2 px-10 py-2 bg-gray-500 inline-block rounded-[10px] select-none" 
          onClick={() => autoStep()}
        >
          Auto Step
        </div>

        <div 
          class="ml-2 px-10 py-2 bg-gray-500 inline-block rounded-[10px] select-none" 
          onClick={() => invoke("goto", { func: "_start" })}
        >
          Go to _start
        </div>

        <div class="ml-2 inline-block">Program Counter: { pc() }</div>
      </div>

      <div class="bg-gray-300 flex h-[90vh]">
        <div ref={bytecodeContainer} class="bg-gray-200 w-[15%] overflow-auto m-2"></div>
        <div class="w-[85%]">
          <div ref={heapContainer} class="bg-gray-200 h-[65%] overflow-auto m-2"></div>
          <div ref={stackContainer} class="bg-gray-200 h-[calc(10%-2rem)] overflow-auto m-2 flex items-center"></div>
          <div ref={explainContainer} class="bg-gray-200 h-[25%] overflow-auto m-2 p-2">Explain goes here </div>
        </div>
      </div>
    </>
  );
}

export default App;
