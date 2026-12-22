import { useState } from "react";
import { Modal, type MenuItem } from "./Modal";

export function CommandSearch({ onClose, menus }: { onClose:()=>void; menus:{label:string;items:MenuItem[]}[] }) {
  const [query,setQuery]=useState("");
  const [cursor,setCursor]=useState(0);
  const words=query.trim().toLowerCase().split(/\s+/).filter(Boolean);
  const commands=menus.flatMap(({label,items})=>items.flatMap(item=>item.kind==="item" && !item.disabled ? [{group:label,item}] : []));
  const matches=commands.filter(({group,item})=>words.every(token=>(group+" "+item.label).toLowerCase().includes(token)));
  const invoke=(i:number)=>{
    const command=matches[i]; if(!command)return;
    onClose();
    command.item.onSelect();
  };
  return <Modal open onClose={onClose} title="Operator Search" subtitle="Search commands available in the current editor." icon="search">
    <div className="command-search">
      <input type="search" aria-label="Search editor commands" placeholder="Type a command…" value={query}
        autoFocus onChange={e=>{setQuery(e.currentTarget.value);setCursor(0);}}
        onKeyDown={e=>{
          if(e.key==="Enter"){e.preventDefault();invoke(cursor);}
          if(e.key==="ArrowDown"){e.preventDefault();setCursor(i=>Math.min(matches.length-1,i+1));}
          if(e.key==="ArrowUp"){e.preventDefault();setCursor(i=>Math.max(0,i-1));}
        }} />
      <div className="command-results">
        {matches.slice(Math.max(0,cursor-6),Math.max(12,cursor+6)).map(({group,item},n)=>{
          const index=n+Math.max(0,cursor-6);
          return <button key={group+":"+item.label} aria-current={index===cursor} onMouseEnter={()=>setCursor(index)} onClick={()=>invoke(index)}>
            <span>{item.label}</span><small>{item.shortcut ?? group}</small>
          </button>;
        })}
        {!matches.length && <small>No matching commands.</small>}
      </div>
    </div>
  </Modal>;
}
