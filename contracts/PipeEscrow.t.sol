// SPDX-License-Identifier: MIT
pragma solidity ^0.8.27;

import "forge-std/Test.sol";
import "./PipeEscrow.sol";

contract PipeEscrowTest is Test {
    PipeEscrow public pipe;
    address public consumer;
    address public provider;
    
    uint256 constant RATE = 10000000000000; // 0.00001 ETH per unit
    uint256 constant DEPOSIT = 500000000000000000; // 0.5 ETH
    
    function setUp() public {
        consumer = address(0x1);
        provider = address(0x2);
        
        vm.deal(consumer, 10 ether);
        vm.deal(provider, 10 ether);
        
        pipe = new PipeEscrow();
        
        vm.prank(consumer);
        pipe.initialize(provider);
    }
    
    function testInitialize() public {
        assertEq(pipe.consumer(), consumer);
        assertEq(pipe.provider(), provider);
        assertFalse(pipe.isOpen());
    }
    
    function testOpen() public {
        vm.prank(consumer);
        pipe.open{value: DEPOSIT}(RATE);
        
        assertTrue(pipe.isOpen());
        assertEq(pipe.deposited(), DEPOSIT);
        assertEq(pipe.consumed(), 0);
        assertEq(pipe.ratePerUnit(), RATE);
    }
    
    function testDeduct() public {
        // Open pipe
        vm.prank(consumer);
        pipe.open{value: DEPOSIT}(RATE);
        
        // Deduct 100 units
        vm.prank(provider);
        pipe.deduct(100);
        
        assertEq(pipe.consumed(), 100 * RATE);
        assertEq(pipe.balance(), DEPOSIT - (100 * RATE));
    }
    
    function testClose() public {
        // Open pipe
        vm.prank(consumer);
        pipe.open{value: DEPOSIT}(RATE);
        
        // Consume some units
        vm.prank(provider);
        pipe.deduct(1000); // 1000 units
        
        uint256 consumed = 1000 * RATE;
        uint256 refund = DEPOSIT - consumed;
        
        uint256 providerBalBefore = provider.balance;
        uint256 consumerBalBefore = consumer.balance;
        
        // Close pipe
        vm.prank(consumer);
        pipe.close();
        
        // Check balances
        assertEq(provider.balance, providerBalBefore + consumed);
        assertEq(consumer.balance, consumerBalBefore + refund);
        assertFalse(pipe.isOpen());
    }
    
    function testReuse() public {
        // First session
        vm.prank(consumer);
        pipe.open{value: DEPOSIT}(RATE);
        
        vm.prank(provider);
        pipe.deduct(100);
        
        vm.prank(consumer);
        pipe.close();
        
        assertFalse(pipe.isOpen());
        
        // Second session (reuse same contract)
        vm.prank(consumer);
        pipe.open{value: DEPOSIT}(RATE);
        
        assertTrue(pipe.isOpen());
        assertEq(pipe.consumed(), 0); // Reset
        assertEq(pipe.deposited(), DEPOSIT);
    }
    
    function testCannotDeductWhenClosed() public {
        vm.prank(provider);
        vm.expectRevert("Pipe not open");
        pipe.deduct(100);
    }
    
    function testCannotDeductInsufficientFunds() public {
        vm.prank(consumer);
        pipe.open{value: DEPOSIT}(RATE);
        
        // Try to deduct more than deposited
        uint256 tooManyUnits = DEPOSIT / RATE + 1;
        
        vm.prank(provider);
        vm.expectRevert("Insufficient funds");
        pipe.deduct(tooManyUnits);
    }
    
    function testOnlyProviderCanDeduct() public {
        vm.prank(consumer);
        pipe.open{value: DEPOSIT}(RATE);
        
        vm.prank(consumer);
        vm.expectRevert("Only provider");
        pipe.deduct(100);
    }
}

