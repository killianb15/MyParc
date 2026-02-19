import { useEffect, useState } from "react"

export default function Header() {
    const [company, setCompany] = useState(null)

    useEffect(() => {
        fetch('http://localhost:3000/companies')
            .then(response => response.json())
            .then(data => {
                setCompany(data[0])
            })
            .catch(error => {
                console.error('Error fetching company name:', error)
            })
    }, [])
    
    return (
        <div className="w-full min-h-screen p-5 bg-gray-100">
            <div style={{ backgroundColor: company?.primary_color }} className="p-4">
                <p style={{ color: company?.secondary_color }}>{company?.name}</p>
            </div>
        </div>
    )
}