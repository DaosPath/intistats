$ErrorActionPreference = 'SilentlyContinue'

Write-Host '=== MSAcpi_ThermalZoneTemperature ==='
Get-CimInstance -Namespace root/wmi -ClassName MSAcpi_ThermalZoneTemperature |
  ForEach-Object {
    $raw = $_.CurrentTemperature
    $c = [math]::Round(($raw / 10.0) - 273.15, 1)
    [PSCustomObject]@{ Name = $_.InstanceName; Raw = $raw; C = $c }
  } | Format-Table -AutoSize | Out-String | Write-Host

Write-Host '=== Win32 ThermalZoneInformation ==='
Get-CimInstance -ClassName Win32_PerfFormattedData_Counters_ThermalZoneInformation |
  ForEach-Object {
    [PSCustomObject]@{
      Name = $_.Name
      Temperature = $_.Temperature
      HighPrecision = $_.HighPrecisionTemperature
    }
  } | Format-Table -AutoSize | Out-String | Write-Host

Write-Host '=== LibreHardwareMonitor ==='
Get-CimInstance -Namespace root/LibreHardwareMonitor -ClassName Sensor |
  Where-Object { $_.SensorType -match 'Temperature|Fan' } |
  Select-Object Name, SensorType, Value -First 25 |
  Format-Table -AutoSize | Out-String | Write-Host

Write-Host '=== OpenHardwareMonitor ==='
Get-CimInstance -Namespace root/OpenHardwareMonitor -ClassName Sensor |
  Where-Object { $_.SensorType -match 'Temperature|Fan' } |
  Select-Object Name, SensorType, Value -First 25 |
  Format-Table -AutoSize | Out-String | Write-Host
