import { useEffect, useState } from 'react'
import reactLogo from './assets/react.svg'
import viteLogo from '/vite.svg'
import './App.css'
import Header from './header.jsx'
function App() {
  const [count, setCount] = useState(0)
  const [companyname, setCompanyname] = useState()
  useEffect(() => {
    fetch('http://127.0.0.1:3000/companies')
      .then((response) => response.json())
      .then((data) => {
        setCompanyname(data[0].name) // c'est un tableau
      })
      .catch((error) => {
        console.error('Error fetching company name:', error)
      })
  }, [])
  console.log('Company Name:', companyname)
  return (
    <>
    <Header/>
      <div className="w-full min-h-screen p-5 bg-gray-100">
        <div className="bg-blue-100 p-4">
          <a href="https://vite.dev" target="_blank">
            <img src={viteLogo} className="logo" alt="Vite logo" />
          </a>
          <a href="https://react.dev" target="_blank">
            <img src={reactLogo} className="logo react" alt="React logo" />
          </a>
        </div>
        <h1>{companyname}</h1>
        <div className="card">
          <button onClick={() => setCount((count) => count + 1)}>
            count is {count}
          </button>
          <p>
            Edit <code>src/App.jsx</code> and save to test HMR
          </p>
        </div>
        <p className="read-the-docs">
          Click on the Vite and React logos to learn more
        </p>
      </div>
    </>
  )
}

export default App
