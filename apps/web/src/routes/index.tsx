import { createFileRoute } from '@tanstack/react-router'
import { useState } from 'react'
import { invoke } from '@tauri-apps/api/core'

import { Input } from '@/components/ui/input'
import { Button } from '@/components/ui/button'

import reactLogo from '../assets/react.svg';

export const Route = createFileRoute('/')({
  component: Index
})

function Index() {
  const [ greetMsg, setGreetMsg ] = useState('');
  const [ name, setName ] = useState('');

  async function greet() {
    // Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
    setGreetMsg(await invoke('greet', { name }));
  }

  return (
    <main className='flex min-h-screen flex-col items-center justify-center p-24 gap-8'>
      <h1>Welcome to Tauri + React</h1>

      <div className='flex items-center justify-center gap-8'>
        <a href='https://vite.dev' target='_blank'>
          <img src='/vite.svg' className='w-20' alt='Vite logo' />
        </a>
        <a href='https://tauri.app' target='_blank'>
          <img src='/tauri.svg' className='w-20' alt='Tauri logo' />
        </a>
        <a href='https://react.dev' target='_blank'>
          <img src={ reactLogo } className='w-20' alt='React logo' />
        </a>
      </div>
      <p>Click on the Tauri, Vite, and React logos to learn more.</p>

      <form
        className='flex items-center gap-4'
        onSubmit={ (e) => {
          e.preventDefault();
          greet();
        } }
      >
        <Input
          id='greet-input'
          onChange={ (e) => setName(e.currentTarget.value) }
          placeholder='Enter a name...'
        />
        <Button type='submit'>Greet</Button>
      </form>
      <p>{ greetMsg }</p>
    </main>
  );
}
