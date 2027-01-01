import { useState } from 'react';
import { createRoot } from 'react-dom/client';

// How many tasks to start with: `?5000` in the address, or 20.
const count = Number(location.search.slice(1)) || 20;
const initial = () => Array.from({ length: count }, (_, i) => ({ name: `Task ${i + 1}`, done: false }));

function App() {
  const [items, setItems] = useState(initial);
  const [draft, setDraft] = useState('');
  const add = () => {
    if (draft) {
      setItems([...items, { name: draft, done: false }]);
      setDraft('');
    }
  };
  const toggle = (i) => setItems(items.map((t, j) => (j === i ? { ...t, done: !t.done } : t)));
  return (
    <div className="app">
      <div className="new">
        <input placeholder="New task" value={draft} onChange={(e) => setDraft(e.target.value)} />
        <button onClick={add}>Add</button>
      </div>
      <div>{items.filter((t) => !t.done).length} left</div>
      <div className="list">
        {items.map((t, i) => (
          <label key={i}>
            <input type="checkbox" checked={t.done} onChange={() => toggle(i)} /> {t.name}
          </label>
        ))}
      </div>
    </div>
  );
}

createRoot(document.getElementById('main')).render(<App />);
