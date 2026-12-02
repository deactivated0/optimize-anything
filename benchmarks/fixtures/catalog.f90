program catalog
    use iso_fortran_env, only: int64
    implicit none
    integer, parameter :: rows = 5000, queries = 7000, domain = 20011
    logical, parameter :: indexed = 0 == 1
    integer :: keys(0:rows-1), prices(0:rows-1), idx(0:domain-1)
    integer :: i, j, target, price
    integer(int64) :: checksum

    idx = 0
    do i = 0, rows - 1
        keys(i) = mod(i * 7919 + 17, domain)
        prices(i) = mod(i * 31 + 11, 10007)
        if (indexed) idx(keys(i)) = prices(i)
    end do
    checksum = 0
    do j = 0, queries - 1
        target = mod(j * 3571 + 23, domain)
        price = 0
        if (indexed) then
            price = idx(target)
        else
            do i = 0, rows - 1
                if (keys(i) == target) then
                    price = prices(i)
                    exit
                end if
            end do
        end if
        checksum = checksum + int(price, int64) * (j + 1)
    end do
    print '(i0)', checksum
end program catalog
